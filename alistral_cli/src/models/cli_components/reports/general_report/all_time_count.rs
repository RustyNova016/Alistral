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
    let rate =
        listens.time_frame().duration() / listens.current_stats().listens().listen_count() as i32;
    let rate = HumanDurationFormat::from(rate).alistral_green();

    let dur_rate = listens
        .time_frame()
        .duration()
        .num_seconds()
        .div_euclid(current_dur.num_seconds());
    let dur_rate = HumanDurationFormat::from(TimeDelta::new(dur_rate, 0)).alistral_green();

    writeln!(
        out,
        "You went from {} total listen to {}. That's 1 listen every {rate}, or 1 second of music every {dur_rate}",
        listens.previous_all_time_stats().listens().listen_count().alistral_green(),
        listens.current_all_time_stats().listens().listen_count().alistral_green()
    )
    .context(FormatSnafu)?;

    Ok(())
}
