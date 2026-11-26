/// Why an allocation was made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cause {
    /// Named on the payment and booked when it was posted.
    Posting,
    /// Applied by hand to a posted payment.
    Manual,
    /// A down payment applied to a bill of its purchase order.
    DownPayment,
}

impl Cause {
    /// As stored, and as `cause` in `vendor_payment.allocated`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Posting => "posting",
            Self::Manual => "manual",
            Self::DownPayment => "down_payment",
        }
    }
}
