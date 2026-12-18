use super::types::Person4;
use super::RawDatabase;
use super::Table;
use crate::error::Error;
use crate::globals::GLOBALS;
use heed::DatabaseFlags;
use std::sync::OnceLock;

static PERSON4_DB: OnceLock<RawDatabase> = OnceLock::new();

pub struct Person4Table {}

impl Table for Person4Table {
    type Item = Person4;

    fn lmdb_name() -> &'static str {
        "person4"
    }

    fn db() -> Result<RawDatabase, Error> {
        GLOBALS
            .db()
            .table(&PERSON4_DB, Some(Self::lmdb_name()), DatabaseFlags::empty())
    }
}
