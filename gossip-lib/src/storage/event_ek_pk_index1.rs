use crate::error::Error;
use crate::storage::{RawDatabase, Storage};
use heed::DatabaseFlags;
use std::sync::OnceLock;

// EventKind:PublicKey -> Id
// (pubkey is event author)
// (dup keys, so multiple Ids per key)
//   val: id.as_slice() | Id(val[0..32].try_into()?)

static EVENT_EK_PK_INDEX1_DB: OnceLock<RawDatabase> = OnceLock::new();

impl Storage {
    pub(super) fn db_event_ek_pk_index1(&self) -> Result<RawDatabase, Error> {
        self.table(
            &EVENT_EK_PK_INDEX1_DB,
            Some("event_ek_pk_index"),
            DatabaseFlags::DUP_SORT | DatabaseFlags::DUP_FIXED,
        )
    }
}
