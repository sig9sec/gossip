use crate::error::Error;
use crate::storage::{RawDatabase, Storage};
use heed::DatabaseFlags;
use std::sync::OnceLock;

static GENERAL_DB: OnceLock<RawDatabase> = OnceLock::new();

impl Storage {
    pub(super) fn db_general(&self) -> Result<RawDatabase, Error> {
        self.table(&GENERAL_DB, None, DatabaseFlags::empty())
    }
}
