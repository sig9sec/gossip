use crate::error::Error;
use crate::storage::{RawDatabase, Storage};
use heed::DatabaseFlags;
use heed::RwTxn;
use nostr_types::Id;
use std::sync::OnceLock;

// Id -> ()
//   key: id.as_slice()
//   val: vec![]

static EVENT_VIEWED1_DB: OnceLock<RawDatabase> = OnceLock::new();

impl Storage {
    pub(super) fn db_event_viewed1(&self) -> Result<RawDatabase, Error> {
        self.table(
            &EVENT_VIEWED1_DB,
            Some("event_viewed"),
            DatabaseFlags::empty(),
        )
    }

    pub(crate) fn get_event_viewed1_size(&self) -> Result<usize, Error> {
        let txn = self.env.read_txn()?;
        let stat = self.db_event_viewed1()?.stat(&txn)?;
        Ok(stat.page_size as usize
            * (stat.branch_pages + stat.leaf_pages + stat.overflow_pages + 2))
    }

    pub(crate) fn mark_event_viewed1<'a>(
        &'a self,
        id: Id,
        rw_txn: Option<&mut RwTxn<'a>>,
    ) -> Result<(), Error> {
        let bytes = vec![];

        let mut local_txn = None;
        let txn = maybe_local_txn!(self, rw_txn, local_txn);

        self.db_event_viewed1()?.put(txn, id.as_slice(), &bytes)?;

        maybe_local_txn_commit!(local_txn);

        Ok(())
    }

    pub(crate) fn is_event_viewed1(&self, id: Id) -> Result<bool, Error> {
        let txn = self.env.read_txn()?;
        Ok(self.db_event_viewed1()?.get(&txn, id.as_slice())?.is_some())
    }
}
