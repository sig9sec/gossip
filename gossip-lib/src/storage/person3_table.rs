use super::types::Person3;
use super::RawDatabase;
use super::Table;
use crate::error::Error;
use crate::globals::GLOBALS;
use heed::DatabaseFlags;
use std::sync::OnceLock;

static PERSON3_DB: OnceLock<RawDatabase> = OnceLock::new();

pub struct Person3Table {}

impl Table for Person3Table {
    type Item = Person3;

    fn lmdb_name() -> &'static str {
        "person3"
    }

    fn db() -> Result<RawDatabase, Error> {
        GLOBALS
            .db()
            .table(&PERSON3_DB, Some(Self::lmdb_name()), DatabaseFlags::empty())
    }
}
