use alistral_core::cli::colors::AlistralColors as _;
use alistral_core::datastructures::entity_with_listens::collection::EntityWithListensCollection;
use alistral_core::datastructures::listen_collection::traits::ListenCollectionReadable;

use crate::models::cli_components::comp_arrow::ComparisonArrow;
use crate::models::cli_components::formaters::human_duration::HumanDurationFormat;
use crate::models::cli_components::reports::utils::percentage::percentage;

pub(super) fn discovery_duration<Ent, Lis>(
    current_discoveries: EntityWithListensCollection<Ent, Lis>,
    previous_discoveries: EntityWithListensCollection<Ent, Lis>,

    current_recordings: EntityWithListensCollection<Ent, Lis>,
    previous_recordings: EntityWithListensCollection<Ent, Lis>,
) -> String
where
    EntityWithListensCollection<Ent, Lis>: ListenCollectionReadable,
{
    let current_discovered_count = current_discoveries.total_duration();
    let previous_discovered_count = previous_discoveries.total_duration();

    let current_track_count = current_recordings.total_duration();
    let previous_track_count = previous_recordings.total_duration();

    let current_percent_discovered = percentage(
        current_discovered_count.num_seconds(),
        current_track_count.num_seconds(),
    );

    let previous_percent_discovered = percentage(
        previous_discovered_count.num_seconds(),
        previous_track_count.num_seconds(),
    );

    format!(
        "Corresponding to {} [{} {}] ({}% of the total listened time [{} {}%])",
        HumanDurationFormat::from(current_discovered_count).alistral_green(),
        ComparisonArrow::greater_is_better(current_discovered_count, previous_discovered_count),
        HumanDurationFormat::from(previous_discovered_count).alistral_green(),
        current_percent_discovered.alistral_green(),
        ComparisonArrow::greater_is_better(current_percent_discovered, previous_percent_discovered),
        previous_percent_discovered.alistral_green()
    )
}
