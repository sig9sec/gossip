use crate::error::Error;
use crate::storage::{RawDatabase, Storage};
use heed::DatabaseFlags;
use std::sync::OnceLock;

// Kind:Pubkey:d-tag -> RelationshipByAddr1:Id
//   (has dups)

static RELATIONSHIPS_BY_ADDR1_DB: OnceLock<RawDatabase> = OnceLock::new();

impl Storage {
    pub(super) fn db_relationships_by_addr1(&self) -> Result<RawDatabase, Error> {
        self.table(
            &RELATIONSHIPS_BY_ADDR1_DB,
            Some("relationships_by_addr1"),
            DatabaseFlags::DUP_SORT,
        )
    }
}
