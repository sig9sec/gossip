use super::types::Following;
use super::RawDatabase;
use super::Table;
use crate::error::Error;
use crate::globals::GLOBALS;
use heed::DatabaseFlags;
use std::sync::OnceLock;

static FOLLOWINGS_DB: OnceLock<RawDatabase> = OnceLock::new();

pub struct FollowingsTable {}

impl Table for FollowingsTable {
    type Item = Following;

    fn lmdb_name() -> &'static str {
        "followings"
    }

    fn db() -> Result<RawDatabase, Error> {
        GLOBALS.db().table(
            &FOLLOWINGS_DB,
            Some(Self::lmdb_name()),
            DatabaseFlags::empty(),
        )
    }
}
