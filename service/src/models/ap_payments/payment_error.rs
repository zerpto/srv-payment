/// Why a vendor payment, or a change to it, was refused. Each is a `4xx` with
/// its own code (see `http::v1::controllers::problems`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaymentError {
    UnknownVendor,
    UnknownCashAccount,
    UnknownCreditCard,
    CreditCardArchived,
    CreditLimitExceeded,
    UnknownPurchaseOrder,
    UnknownInvoice,
    InvoiceNotPosted,
    VendorMismatch,
    AllocationsExceedAmount,
    ExceedsUnallocated,
    ExceedsAmountDue,
    CurrencyMismatch,
    PeriodClosed,
    AllocationNotFound,
    PayableAccountMissing,
    AdvanceAccountMissing,
    NotDraft,
    NotEditable,
    NotCancellable,
    NotVoidable,
    NotPosted,
    /// Another request is changing the payment right now, or it changed
    /// between the checks and the write.
    Busy,
}
