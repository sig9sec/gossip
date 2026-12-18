use crate::error::{Error, ErrorKind};
use crate::globals::GLOBALS;
use crate::storage::{RawDatabase, Storage};
use heed::DatabaseFlags;
use nostr_types::Id;
use std::sync::OnceLock;

// Id -> ()
//   key: id.as_slice()
//   val: vec![]

static UNINDEXED_GIFTWRAPS1_DB: OnceLock<RawDatabase> = OnceLock::new();

impl Storage {
    pub(super) fn db_unindexed_giftwraps1(&self) -> Result<RawDatabase, Error> {
        self.table(
            &UNINDEXED_GIFTWRAPS1_DB,
            Some("unindexed_giftwraps"),
            DatabaseFlags::empty(),
        )
    }

    pub(crate) async fn index_unindexed_giftwraps1(&self) -> Result<(), Error> {
        if !GLOBALS.identity.is_unlocked() {
            return Err(ErrorKind::NoPrivateKey.into());
        }

        let mut ids: Vec<Id> = Vec::new();
        let txn = self.env.read_txn()?;
        let iter = self.db_unindexed_giftwraps1()?.iter(&txn)?;
        for result in iter {
            let (key, _val) = result?;
            let a: [u8; 32] = key.try_into()?;
            let id = Id(a);
            ids.push(id);
        }

        let mut txn = self.env.write_txn()?;
        for id in ids {
            if let Some(event) = self.read_event(id)? {
                self.write_event_akci_index(
                    event.pubkey,
                    event.kind,
                    event.created_at,
                    event.id,
                    Some(&mut txn),
                )?;
                self.write_event_kci_index(event.kind, event.created_at, event.id, Some(&mut txn))?;
                self.write_event_tci_index(&event, Some(&mut txn)).await?;
            }
            self.db_unindexed_giftwraps1()?
                .delete(&mut txn, id.as_slice())?;
        }

        txn.commit()?;

        Ok(())
    }
}
