/// How the cash of a vendor payment moved. A payment charged to a credit card
/// has none.
pub const METHODS: [&str; 3] = ["bank_transfer", "cash", "other"];

/// The method of a cash payment that names none.
pub const DEFAULT_METHOD: &str = "bank_transfer";
