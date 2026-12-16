use crate::error::Error;
use crate::storage::{RawDatabase, Storage};
use heed::DatabaseFlags;
use std::sync::OnceLock;

// Id:Id -> RelationshipById1
//   key: id.as_slice(), id.as_slice() | Id(val[32..64].try_into()?)
//   val:  relationship_by_id.write_to_vec() | RelationshipById1::read_from_buffer(val)

// NOTE: this means the SECOND Id relates to the FIRST Id, e.g.
//     id2 replies to id1
//     id2 reacts to id1
//     id2 deletes id1
//     id2 is a zap receipt on id1

static RELATIONSHIPS_BY_ID1_DB: OnceLock<RawDatabase> = OnceLock::new();

impl Storage {
    pub(super) fn db_relationships_by_id1(&self) -> Result<RawDatabase, Error> {
        self.table(
            &RELATIONSHIPS_BY_ID1_DB,
            Some("relationships_by_id1"),
            DatabaseFlags::empty(),
        )
    }
}
