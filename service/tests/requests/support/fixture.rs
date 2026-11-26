use uuid::Uuid;
use zerpto_payment::http::ids::{self, ids};

/// The users and records the stand-ins know.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fixture {
    /// May do everything.
    Owner,
    /// Holds only the `.read` permissions.
    Reader,
    /// Holds nothing.
    Outsider,
    Customer,
    ArchivedCustomer,
    Vendor,
    OtherVendor,
    /// Active, its ledger account takes postings.
    CashAccount,
    ArchivedCashAccount,
    /// Active, limit 1,500,000, 1,000,000 owed.
    CreditCard,
    ArchivedCreditCard,
    /// A posted invoice of `Customer`, 1,000,000 due.
    Invoice,
    /// A draft invoice of `Customer`.
    DraftInvoice,
    /// A posted invoice of `ArchivedCustomer`.
    OtherCustomersInvoice,
    /// A posted bill of `Vendor`, 1,000,000 due.
    Bill,
    /// A posted bill of `Vendor`, 500,000 due.
    SecondBill,
    /// A draft bill of `Vendor`.
    DraftBill,
    /// A posted bill of `OtherVendor`.
    OtherVendorsBill,
    /// A purchase order of `Vendor`.
    PurchaseOrder,
    /// A purchase order of `OtherVendor`.
    OtherPurchaseOrder,
    CashLedger,
    CardLedger,
    Receivable,
    Unearned,
    Payable,
    Advance,
}

impl Fixture {
    pub const fn uuid(self) -> Uuid {
        Uuid::from_u128(0x0192_f000_0000_7000_8000_0000_0000_0000 + self as u128)
    }

    /// The API id; users are written as IAM writes them.
    pub fn id(self) -> String {
        let prefix = match self {
            Self::Owner | Self::Reader | Self::Outsider => return format!("usr-{}", self.uuid()),
            Self::Customer | Self::ArchivedCustomer => ids::CUSTOMER,
            Self::Vendor | Self::OtherVendor => ids::VENDOR,
            Self::CashAccount | Self::ArchivedCashAccount => ids::CASH_ACCOUNT,
            Self::CreditCard | Self::ArchivedCreditCard => ids::CREDIT_CARD,
            Self::Invoice | Self::DraftInvoice | Self::OtherCustomersInvoice => ids::AR_INVOICE,
            Self::Bill | Self::SecondBill | Self::DraftBill | Self::OtherVendorsBill => {
                ids::AP_INVOICE
            }
            Self::PurchaseOrder | Self::OtherPurchaseOrder => ids::PURCHASE_ORDER,
            Self::CashLedger
            | Self::CardLedger
            | Self::Receivable
            | Self::Unearned
            | Self::Payable
            | Self::Advance => return self.uuid().to_string(),
        };
        ids(prefix).encode(&self.uuid())
    }
}
