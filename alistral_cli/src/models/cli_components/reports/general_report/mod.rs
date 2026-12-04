use core::fmt::Write as _;

use alistral_core::cli::colors::AlistralColors as _;
use alistral_core::datastructures::listen_collection::traits::ListenCollectionReadable as _;
use alistral_core::models::listen_statistics_data::ListenStatisticsData;
use chrono::DateTime;
use chrono::Local;
use rust_decimal::Decimal;
use snafu::ResultExt as _;

use crate::models::cli_components::comp_arrow::ComparisonArrow;
use crate::models::cli_components::formaters::human_duration::HumanDurationFormat;
use crate::models::cli_components::formaters::title::Title;
use crate::models::cli_components::reports::general_report::all_time_count::all_time_counts;
use crate::models::cli_components::reports::general_report::edge_listens::edge_listens;
use crate::models::cli_components::reports::general_report::error::FormatSnafu;
use crate::models::cli_components::reports::general_report::error::GeneralReportError;
use crate::models::cli_components::reports::general_report::error::RecordingStatsSnafu;
use crate::tools::report::listen_data::ReportListenData;

pub mod all_time_count;
pub mod edge_listens;
pub mod error;

pub async fn general_stats_report(
    listens: &ReportListenData,
    current_stats: &ListenStatisticsData,
    previous_stats: &ListenStatisticsData,
    start_time: DateTime<Local>,
    end_time: DateTime<Local>,
) -> Result<String, GeneralReportError> {
    let mut out = String::new();

    let current_count = current_stats.listens().listen_count();
    let old_count = previous_stats.listens().listen_count();

    let current_recordings = current_stats
        .recording_stats()
        .await
        .context(RecordingStatsSnafu)?;
    let current_dur = current_recordings.total_duration();

    let old_dur = previous_stats
        .recording_stats()
        .await
        .unwrap()
        .total_duration();

    writeln!(
        out,
        "{}",
        Title::new(format!(
            "Listen Report ({} - {})",
            start_time.format("%d/%m/%Y %H:%M"),
            end_time.format("%d/%m/%Y %H:%M")
        ))
    )
    .context(FormatSnafu)?;
    writeln!(out).context(FormatSnafu)?;
    writeln!(out, "In this period you:").context(FormatSnafu)?;
    writeln!(
        out,
        "  - You made {} listens [{} {}]",
        current_count.alistral_green(),
        ComparisonArrow::greater_is_better(current_count, old_count),
        old_count.alistral_green(),
    )
    .context(FormatSnafu)?;
    writeln!(
        out,
        "  - That's {} [{} {}]",
        HumanDurationFormat::from(current_dur).alistral_green(),
        ComparisonArrow::greater_is_better(current_dur, old_dur),
        HumanDurationFormat::from(old_dur).alistral_green(),
    )
    .context(FormatSnafu)?;

    let period_duration = end_time - start_time;
    let current_percent = (Decimal::new(current_dur.num_seconds(), 0)
        / Decimal::new(period_duration.num_seconds(), 0))
        * Decimal::ONE_HUNDRED;
    let previous_percent = (Decimal::new(old_dur.num_seconds(), 0)
        / Decimal::new(period_duration.num_seconds(), 0))
        * Decimal::ONE_HUNDRED;

    writeln!(
        out,
        "  - Which is {}% of the whole period [{} {}%]",
        current_percent.round_dp(2).alistral_green(),
        ComparisonArrow::greater_is_better(current_percent, previous_percent),
        previous_percent.round_dp(2).alistral_green(),
    )
    .context(FormatSnafu)?;
    writeln!(out).context(FormatSnafu)?;

    all_time_counts(&mut out, listens, current_dur)?;
    writeln!(out).context(FormatSnafu)?;
    edge_listens(&mut out, current_recordings).await?;

    Ok(out)
}
