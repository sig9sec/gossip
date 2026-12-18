use crate::error::Error;
use crate::storage::{RawDatabase, Storage};
use heed::DatabaseFlags;
use std::sync::OnceLock;

// Kind:Pubkey:d-tag -> RelationshipByAddr2:Id
//   (has dups)

static RELATIONSHIPS_BY_ADDR2_DB: OnceLock<RawDatabase> = OnceLock::new();

impl Storage {
    pub(super) fn db_relationships_by_addr2(&self) -> Result<RawDatabase, Error> {
        self.table(
            &RELATIONSHIPS_BY_ADDR2_DB,
            Some("relationships_by_addr2"),
            DatabaseFlags::DUP_SORT,
        )
    }
}
