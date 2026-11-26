/// Why a customer payment was refused. Each is a `4xx` with its own code (see
/// `http::v1::controllers::problems`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaymentError {
    UnknownCustomer,
    UnknownInvoice,
    InvoiceNotPayable,
    UnknownCashAccount,
    AllocationsExceedAmount,
    ExceedsAmountDue,
    CurrencyMismatch,
    PeriodClosed,
    ReceivableAccountMissing,
    UnearnedAccountMissing,
    /// Another request is recording this payment right now.
    Busy,
}
