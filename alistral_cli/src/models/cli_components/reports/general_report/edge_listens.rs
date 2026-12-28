use core::fmt::Write as _;

use alistral_core::datastructures::entity_with_listens::recording::collection::RecordingWithListensCollection;
use snafu::ResultExt as _;
use tuillez::formatter::FormatWithAsyncDyn as _;

use crate::models::cli_components::reports::general_report::error::FormatSnafu;
use crate::models::cli_components::reports::general_report::error::GeneralReportError;
use crate::utils::constants::LISTENBRAINZ_FMT;

pub(super) async fn edge_listens(
    out: &mut String,
    current_recordings: &RecordingWithListensCollection,
) -> Result<(), GeneralReportError> {
    let Some(first_recording) = current_recordings.get_oldest_entity_listen() else {
        // No listens in this period
        return Ok(());
    };

    writeln!(
        out,
        "The first listen of that period is {} at {}",
        first_recording
            .0
            .entity()
            .format_with_async(&LISTENBRAINZ_FMT)
            .await
            .unwrap(),
        first_recording
            .1
            .listened_at_as_datetime()
            .format("%d/%m/%Y %H:%M:%S")
    )
    .context(FormatSnafu)?;

    let latest_recording = current_recordings
        .get_latest_entity_listen()
        .expect("The Report as at least one listen");

    writeln!(
        out,
        "And the lastest listen is {} at {}",
        latest_recording
            .0
            .entity()
            .format_with_async(&LISTENBRAINZ_FMT)
            .await
            .unwrap(),
        latest_recording
            .1
            .listened_at_as_datetime()
            .format("%d/%m/%Y %H:%M:%S")
    )
    .context(FormatSnafu)?;

    Ok(())
}
