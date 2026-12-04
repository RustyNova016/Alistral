use musicbrainz_db_lite::models::listenbrainz::listen::Listen;

use crate::datastructures::entity_with_listens::EntityWithListens;
use crate::datastructures::entity_with_listens::collection::EntityWithListensCollection;
use crate::datastructures::listen_collection::traits::ListenCollectionReadable;

impl<Ent, Lis> ListenCollectionReadable for EntityWithListensCollection<Ent, Lis>
where
    Lis: ListenCollectionReadable,
{
    fn iter_listens(&self) -> impl Iterator<Item = &Listen> {
        self.iter().flat_map(|lis| lis.iter_listens())
    }
}

impl<Ent, Lis> EntityWithListensCollection<Ent, Lis>
where
    Lis: ListenCollectionReadable,
{
    /// Returns the entity stats of the entity containing the oldest listen. Return that listen as well.
    pub fn get_oldest_entity_listen(&self) -> Option<(&EntityWithListens<Ent, Lis>, &Listen)> {
        let listen = self.get_oldest_listen()?;

        for stats in self.iter() {
            if stats.contain_listen(listen.id) {
                return Some((stats, listen));
            }
        }

        None
    }

    /// Returns the entity stats of the entity containing the oldest listen. Return that listen as well.
    pub fn get_latest_entity_listen(&self) -> Option<(&EntityWithListens<Ent, Lis>, &Listen)> {
        let listen = self.get_latest_listen()?;

        for stats in self.iter() {
            if stats.contain_listen(listen.id) {
                return Some((stats, listen));
            }
        }

        None
    }
}
