use super::types::Handler;
use super::RawDatabase;
use super::Table;
use crate::error::Error;
use crate::globals::GLOBALS;
use heed::DatabaseFlags;
use std::sync::OnceLock;

static HANDLERS_DB: OnceLock<RawDatabase> = OnceLock::new();

pub struct HandlersTable {}

impl Table for HandlersTable {
    type Item = Handler;

    fn lmdb_name() -> &'static str {
        "handlers"
    }

    fn db() -> Result<RawDatabase, Error> {
        GLOBALS.db().table(
            &HANDLERS_DB,
            Some(Self::lmdb_name()),
            DatabaseFlags::empty(),
        )
    }
}
