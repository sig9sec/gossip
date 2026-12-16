use crate::error::Error;
use crate::storage::types::RelationshipById2;
use crate::storage::{RawDatabase, Storage};
use heed::DatabaseFlags;
use heed::RwTxn;
use nostr_types::Id;
use speedy::{Readable, Writable};
use std::sync::OnceLock;

// Id:Id -> RelationshipById2
//   key: id.as_slice(), id.as_slice() | Id(val[32..64].try_into()?)
//   val:  relationship_by_id.write_to_vec() | RelationshipById2::read_from_buffer(val)

// NOTE: this means the SECOND Id relates to the FIRST Id, e.g.
//     id2 replies to id1
//     id2 reacts to id1
//     id2 deletes id1
//     id2 is a zap receipt on id1

static RELATIONSHIPS_BY_ID2_DB: OnceLock<RawDatabase> = OnceLock::new();

impl Storage {
    pub(super) fn db_relationships_by_id2(&self) -> Result<RawDatabase, Error> {
        self.table(
            &RELATIONSHIPS_BY_ID2_DB,
            Some("relationships_by_id2"),
            DatabaseFlags::empty(),
        )
    }

    pub(crate) fn write_relationship_by_id2<'a>(
        &'a self,
        id: Id,
        related: Id,
        relationship_by_id: RelationshipById2,
        rw_txn: Option<&mut RwTxn<'a>>,
    ) -> Result<(), Error> {
        let mut key = id.as_ref().as_slice().to_owned();
        key.extend(related.as_ref());
        let value = relationship_by_id.write_to_vec()?;

        let mut local_txn = None;
        let txn = maybe_local_txn!(self, rw_txn, local_txn);

        self.db_relationships_by_id2()?.put(txn, &key, &value)?;

        maybe_local_txn_commit!(local_txn);

        Ok(())
    }

    pub(crate) fn find_relationships_by_id2(
        &self,
        id: Id,
    ) -> Result<Vec<(Id, RelationshipById2)>, Error> {
        let start_key = id.as_slice();
        let txn = self.env.read_txn()?;
        let iter = self
            .db_relationships_by_id2()?
            .prefix_iter(&txn, start_key)?;
        let mut output: Vec<(Id, RelationshipById2)> = Vec::new();
        for result in iter {
            let (key, val) = result?;
            let id2 = Id(key[32..64].try_into().unwrap());
            let relationship_by_id = RelationshipById2::read_from_buffer(val)?;
            output.push((id2, relationship_by_id));
        }
        Ok(output)
    }
}
