use core::fmt::Write as _;

use alistral_core::cli::colors::AlistralColors as _;
use alistral_core::datastructures::listen_collection::traits::ListenCollectionReadable as _;
use chrono::TimeDelta;
use snafu::ResultExt as _;

use crate::models::cli_components::formaters::human_duration::HumanDurationFormat;
use crate::models::cli_components::reports::general_report::error::FormatSnafu;
use crate::models::cli_components::reports::general_report::error::GeneralReportError;
use crate::tools::report::listen_data::ReportListenData;

pub(super) fn all_time_counts(
    out: &mut String,
    listens: &ReportListenData,
    current_dur: TimeDelta,
) -> Result<(), GeneralReportError> {
    write!(
        out,
        "You went from {} total listen to {}.",
        listens
            .previous_all_time_stats()
            .listens()
            .listen_count()
            .alistral_green(),
        listens
            .current_all_time_stats()
            .listens()
            .listen_count()
            .alistral_green()
    )
    .context(FormatSnafu)?;

    let listen_count = listens.current_stats().listens().listen_count() as i32;
    let current_seconds = current_dur.num_seconds();

    // Without listens, or if no recording has a known length, there is no rate to show
    if listen_count != 0 && current_seconds != 0 {
        let rate = listens.time_frame().duration() / listen_count;
        let rate = HumanDurationFormat::from(rate).alistral_green();

        let dur_rate = listens
            .time_frame()
            .duration()
            .num_seconds()
            .div_euclid(current_seconds);
        let dur_rate = HumanDurationFormat::from(TimeDelta::new(dur_rate, 0)).alistral_green();

        write!(
            out,
            " That's 1 listen every {rate}, or 1 second of music every {dur_rate}"
        )
        .context(FormatSnafu)?;
    }

    writeln!(out).context(FormatSnafu)?;

    Ok(())
}
