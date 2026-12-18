use crate::error::Error;
use crate::storage::{RawDatabase, Storage, MAX_LMDB_KEY};
use heed::DatabaseFlags;
use heed::RwTxn;
use indexmap::IndexMap;
use nostr_types::{Id, RelayUrl, Unixtime};
use std::sync::OnceLock;

// Id:Url -> Unixtime
//   key: key!(id.as_slice(), url.as_str().as_bytes())
//   val: unixtime.0.to_be_bytes()

static EVENT_SEEN_ON_RELAY1_DB: OnceLock<RawDatabase> = OnceLock::new();

impl Storage {
    pub(super) fn db_event_seen_on_relay1(&self) -> Result<RawDatabase, Error> {
        self.table(
            &EVENT_SEEN_ON_RELAY1_DB,
            Some("event_seen_on_relay"),
            DatabaseFlags::empty(),
        )
    }

    pub(crate) fn get_event_seen_on_relay1_size(&self) -> Result<usize, Error> {
        let txn = self.env.read_txn()?;
        let stat = self.db_event_seen_on_relay1()?.stat(&txn)?;
        Ok(stat.page_size as usize
            * (stat.branch_pages + stat.leaf_pages + stat.overflow_pages + 2))
    }

    pub(crate) fn add_event_seen_on_relay1<'a>(
        &'a self,
        id: Id,
        url: &RelayUrl,
        when: Unixtime,
        rw_txn: Option<&mut RwTxn<'a>>,
    ) -> Result<(), Error> {
        let mut key: Vec<u8> = id.as_slice().to_owned();
        key.extend(url.as_str().as_bytes());
        key.truncate(MAX_LMDB_KEY);
        let bytes = when.0.to_be_bytes();

        let mut local_txn = None;
        let txn = maybe_local_txn!(self, rw_txn, local_txn);

        self.db_event_seen_on_relay1()?.put(txn, &key, &bytes)?;

        maybe_local_txn_commit!(local_txn);

        Ok(())
    }

    pub(crate) fn get_event_seen_on_relay1(
        &self,
        id: Id,
    ) -> Result<IndexMap<RelayUrl, Unixtime>, Error> {
        let start_key: Vec<u8> = id.as_slice().to_owned();
        let txn = self.env.read_txn()?;
        let mut output: IndexMap<RelayUrl, Unixtime> = IndexMap::new();
        for result in self
            .db_event_seen_on_relay1()?
            .prefix_iter(&txn, &start_key)?
        {
            let (key, val) = result?;

            // Extract off the Url
            let url = RelayUrl::try_from_str(std::str::from_utf8(&key[32..])?)?;
            let time = Unixtime(i64::from_be_bytes(val[..8].try_into()?));
            output.insert(url, time);
        }
        Ok(output)
    }
}
