use tonic::{Request, Response, Status};
use uuid::Uuid;
use zerpto_core::helpers::format_amount;
use zerpto_proto::accounting::v1::{
    accounts_server::Accounts, cash_accounts_server::CashAccounts,
    credit_cards_server::CreditCards, journal_entries_server::JournalEntries,
    periods_server::Periods, BatchGetAccountsRequest, BatchGetAccountsResponse,
    BatchGetCashAccountsRequest, BatchGetCashAccountsResponse, BatchGetCreditCardsRequest,
    BatchGetCreditCardsResponse, CashAccount, CashAccountStatus, ControlAccount,
    ControlAccountRole, CreditCard, CreditCardStatus, GetControlAccountsRequest,
    GetControlAccountsResponse, GetPeriodForDateRequest, GetPeriodForDateResponse,
    JournalPostingOutcome, JournalReversalOutcome, PeriodStatus, PostJournalEntryRequest,
    PostJournalEntryResponse, ReverseJournalEntryRequest, ReverseJournalEntryResponse,
};

use super::{stub::Stub, Entry, Fixture};

#[tonic::async_trait]
impl Periods for Stub {
    async fn get_period_for_date(
        &self,
        _request: Request<GetPeriodForDateRequest>,
    ) -> Result<Response<GetPeriodForDateResponse>, Status> {
        self.peer()?;
        let status = if self.0.lock().unwrap().period_closed {
            PeriodStatus::Closed
        } else {
            PeriodStatus::Open
        };
        Ok(Response::new(GetPeriodForDateResponse {
            status: status.into(),
        }))
    }
}

#[tonic::async_trait]
impl Accounts for Stub {
    async fn batch_get_accounts(
        &self,
        _request: Request<BatchGetAccountsRequest>,
    ) -> Result<Response<BatchGetAccountsResponse>, Status> {
        Err(Status::unimplemented("not used by payment"))
    }

    async fn get_control_accounts(
        &self,
        request: Request<GetControlAccountsRequest>,
    ) -> Result<Response<GetControlAccountsResponse>, Status> {
        self.peer()?;
        let control_accounts = request
            .into_inner()
            .roles
            .into_iter()
            .map(|role| {
                let account = match ControlAccountRole::try_from(role) {
                    Ok(ControlAccountRole::AccountsReceivable) => Some(Fixture::Receivable),
                    Ok(ControlAccountRole::AccountsPayable) => Some(Fixture::Payable),
                    Ok(ControlAccountRole::VendorAdvances) => Some(Fixture::Advance),
                    Ok(ControlAccountRole::UnearnedRevenue) => Some(Fixture::Unearned),
                    _ => None,
                };
                ControlAccount {
                    role,
                    account_id: account.map(|a| a.uuid().to_string()),
                    accepts_postings: account.is_some(),
                }
            })
            .collect();
        Ok(Response::new(GetControlAccountsResponse {
            control_accounts,
        }))
    }
}

#[tonic::async_trait]
impl CashAccounts for Stub {
    async fn batch_get_cash_accounts(
        &self,
        request: Request<BatchGetCashAccountsRequest>,
    ) -> Result<Response<BatchGetCashAccountsResponse>, Status> {
        self.peer()?;
        let cash_accounts = request
            .into_inner()
            .cash_account_ids
            .into_iter()
            .filter_map(|id| {
                let status = if id == Fixture::CashAccount.uuid().to_string() {
                    CashAccountStatus::Active
                } else if id == Fixture::ArchivedCashAccount.uuid().to_string() {
                    CashAccountStatus::Archived
                } else {
                    return None;
                };
                Some(CashAccount {
                    name: format!("Cash {id}"),
                    cash_account_id: id,
                    status: status.into(),
                    currency: "IDR".to_string(),
                    gl_account_id: Fixture::CashLedger.uuid().to_string(),
                    accepts_postings: true,
                    bank_name: None,
                    account_number: None,
                })
            })
            .collect();
        Ok(Response::new(BatchGetCashAccountsResponse {
            cash_accounts,
        }))
    }
}

#[tonic::async_trait]
impl CreditCards for Stub {
    async fn batch_get_credit_cards(
        &self,
        request: Request<BatchGetCreditCardsRequest>,
    ) -> Result<Response<BatchGetCreditCardsResponse>, Status> {
        self.peer()?;
        let balance = format_amount(&self.0.lock().unwrap().card_balance);
        let credit_cards = request
            .into_inner()
            .credit_card_ids
            .into_iter()
            .filter_map(|id| {
                let status = if id == Fixture::CreditCard.uuid().to_string() {
                    CreditCardStatus::Active
                } else if id == Fixture::ArchivedCreditCard.uuid().to_string() {
                    CreditCardStatus::Archived
                } else {
                    return None;
                };
                Some(CreditCard {
                    name: format!("Card {id}"),
                    credit_card_id: id,
                    status: status.into(),
                    currency: "IDR".to_string(),
                    gl_account_id: Fixture::CardLedger.uuid().to_string(),
                    accepts_postings: true,
                    credit_limit: Some("1500000.00".to_string()),
                    balance: balance.clone(),
                })
            })
            .collect();
        Ok(Response::new(BatchGetCreditCardsResponse { credit_cards }))
    }
}

#[tonic::async_trait]
impl JournalEntries for Stub {
    async fn post_journal_entry(
        &self,
        request: Request<PostJournalEntryRequest>,
    ) -> Result<Response<PostJournalEntryResponse>, Status> {
        self.peer()?;
        let request = request.into_inner();
        let key = (request.source_type, request.source_id.clone());
        let mut state = self.0.lock().unwrap();
        let answer = |outcome: JournalPostingOutcome, id: Option<Uuid>, replayed: bool| {
            PostJournalEntryResponse {
                outcome: outcome.into(),
                journal_entry_id: id.map(|id| id.to_string()),
                journal_entry_number: id.map(|_| "JE-1".to_string()),
                replayed,
                rejected_account_ids: Vec::new(),
            }
        };
        if let Some(entry) = state.entry_mut(&key) {
            let reply = if entry.reversal_entry_id.is_some() {
                answer(JournalPostingOutcome::SourceReversed, None, true)
            } else {
                answer(
                    JournalPostingOutcome::Posted,
                    Some(entry.journal_entry_id),
                    true,
                )
            };
            return Ok(Response::new(reply));
        }
        if let Some((source_type, outcome)) = state.refuse_posts {
            if source_type == request.source_type {
                return Ok(Response::new(answer(outcome, None, false)));
            }
        }
        if state.period_closed {
            return Ok(Response::new(answer(
                JournalPostingOutcome::PeriodClosed,
                None,
                false,
            )));
        }
        let id = Uuid::now_v7();
        state.entries.push((
            key,
            Entry {
                journal_entry_id: id,
                request,
                reversal_entry_id: None,
                reversal_date: None,
            },
        ));
        if std::mem::take(&mut state.lose_next_reply) {
            return Err(Status::unavailable("the answer was lost"));
        }
        Ok(Response::new(answer(
            JournalPostingOutcome::Posted,
            Some(id),
            false,
        )))
    }

    async fn reverse_journal_entry(
        &self,
        request: Request<ReverseJournalEntryRequest>,
    ) -> Result<Response<ReverseJournalEntryResponse>, Status> {
        self.peer()?;
        let request = request.into_inner();
        let key = (request.source_type, request.source_id.clone());
        let mut state = self.0.lock().unwrap();
        let period_closed = state.period_closed;
        let lose = std::mem::take(&mut state.lose_next_reply);
        let answer = |outcome: JournalReversalOutcome, entry: Option<(Uuid, Uuid)>, replayed| {
            ReverseJournalEntryResponse {
                outcome: outcome.into(),
                journal_entry_id: entry.map(|(id, _)| id.to_string()),
                reversal_entry_id: entry.map(|(_, id)| id.to_string()),
                reversal_entry_number: entry.map(|_| "JE-2".to_string()),
                replayed,
            }
        };
        let Some(entry) = state.entry_mut(&key) else {
            return Ok(Response::new(answer(
                JournalReversalOutcome::NotFound,
                None,
                false,
            )));
        };
        if let Some(reversal) = entry.reversal_entry_id {
            return Ok(Response::new(answer(
                JournalReversalOutcome::Reversed,
                Some((entry.journal_entry_id, reversal)),
                true,
            )));
        }
        if period_closed {
            return Ok(Response::new(answer(
                JournalReversalOutcome::PeriodClosed,
                None,
                false,
            )));
        }
        let reversal = Uuid::now_v7();
        entry.reversal_entry_id = Some(reversal);
        entry.reversal_date = Some(request.date);
        let reply = answer(
            JournalReversalOutcome::Reversed,
            Some((entry.journal_entry_id, reversal)),
            false,
        );
        if lose {
            return Err(Status::unavailable("the answer was lost"));
        }
        Ok(Response::new(reply))
    }
}
