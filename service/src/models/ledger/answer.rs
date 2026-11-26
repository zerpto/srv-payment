use uuid::Uuid;

/// What accounting answered to one call that went through.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    Posted {
        journal_entry_id: Uuid,
    },
    Reversed {
        journal_entry_id: Uuid,
        reversal_entry_id: Uuid,
    },
}

impl Answer {
    /// The entry the source has (the one reversed, for a reversal).
    #[must_use]
    pub const fn journal_entry_id(self) -> Uuid {
        match self {
            Self::Posted { journal_entry_id }
            | Self::Reversed {
                journal_entry_id, ..
            } => journal_entry_id,
        }
    }

    /// The reversing entry, for a reversal.
    #[must_use]
    pub const fn reversal_entry_id(self) -> Option<Uuid> {
        match self {
            Self::Posted { .. } => None,
            Self::Reversed {
                reversal_entry_id, ..
            } => Some(reversal_entry_id),
        }
    }
}
