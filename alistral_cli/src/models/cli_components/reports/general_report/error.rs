use alistral_core::datastructures::entity_with_listens::recording::collection::sort::RecordingStatsError;

use crate::interface::errors::friendly_error::FriendlyPanic;
use crate::interface::errors::friendly_error::GetFriendlyError;

#[derive(Debug, snafu::Snafu)]
#[snafu(visibility(pub(super)))]
pub enum GeneralReportError {
    /// Error while formating strings
    FormatError {
        source: core::fmt::Error,

        #[snafu(implicit)]
        location: snafu::Location,
    },

    /// Error while getting recording stats
    RecordingStatsError {
        source: RecordingStatsError,

        #[snafu(implicit)]
        location: snafu::Location,
    },
}

impl GetFriendlyError for GeneralReportError {
    fn get_friendly_error(&self) -> Option<FriendlyPanic> {
        match self {
            Self::FormatError { .. } => None,
            Self::RecordingStatsError { .. } => None,
        }
    }
}
