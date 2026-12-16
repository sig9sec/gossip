use crate::globals::GLOBALS;
use nostr_types::{Event, EventKind, PublicKey, Unixtime};
use sha2::Digest;

/// This represents a DM (direct message) channel which includes a set
/// of participants (usually just one, but can be a small group).
// internally the pubkeys are kept sorted so they can be compared
// that is why we don't expose the inner field directly.
//
// The pubkey of the gossip user is not included. If they send themselves
// a note, that channel has an empty vec.
//
// The second field indicates whether or not we can use NIP-17
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DmChannel(Vec<PublicKey>, bool);

impl DmChannel {
    pub fn new(public_keys: &[PublicKey]) -> DmChannel {
        let mut vec = public_keys.to_owned();
        vec.sort();
        vec.dedup();

        let can_use_nip17 = {
            if let Some(pk) = GLOBALS.identity.public_key() {
                if !matches!(GLOBALS.db().has_dm_relays(pk), Ok(true)) {
                    false
                } else {
                    let mut others_can_use_nip17 = true;
                    for pk in &vec {
                        if !matches!(GLOBALS.db().has_dm_relays(*pk), Ok(true)) {
                            others_can_use_nip17 = false;
                            break;
                        }
                    }
                    others_can_use_nip17
                }
            } else {
                false
            }
        };

        DmChannel(vec, can_use_nip17)
    }

    pub fn keys(&self) -> &[PublicKey] {
        &self.0
    }

    pub fn name(&self) -> String {
        if self.0.is_empty() {
            return match GLOBALS.identity.public_key() {
                Some(pk) => crate::names::best_name_from_pubkey_lookup(&pk),
                None => "[NOBODY]".to_string(),
            };
        }

        let mut output = String::new();
        let mut first = true;
        for pubkey in &self.0 {
            if first {
                first = false;
            } else {
                output.push_str(", ");
            }

            let name = crate::names::best_name_from_pubkey_lookup(pubkey);
            output.push_str(&name);
        }
        output
    }

    pub fn unique_id(&self) -> String {
        let mut hasher = sha2::Sha256::new();
        for pk in &self.0 {
            hasher.update(pk.as_bytes());
        }
        hex::encode(hasher.finalize())
    }

    pub fn can_use_nip17(&self) -> bool {
        self.1
    }

    pub async fn from_event(event: &Event, my_pubkey: Option<PublicKey>) -> Option<DmChannel> {
        let my_pubkey = match my_pubkey {
            Some(pk) => pk,
            None => GLOBALS.identity.public_key()?,
        };

        if event.kind == EventKind::EncryptedDirectMessage {
            let mut people: Vec<PublicKey> = event.people().iter().map(|(pk, _, _)| *pk).collect();
            people.push(event.pubkey);
            people.retain(|p| *p != my_pubkey);
            if people.len() > 1 {
                None
            } else {
                Some(Self::new(&people))
            }
        } else if event.kind == EventKind::GiftWrap {
            if let Ok(rumor) = GLOBALS.identity.unwrap_giftwrap(event).await {
                let rumor_event = rumor.into_event_with_bad_signature();
                let mut people: Vec<PublicKey> =
                    rumor_event.people().iter().map(|(pk, _, _)| *pk).collect();
                people.push(rumor_event.pubkey); // include author too
                people.retain(|p| *p != my_pubkey);
                Some(Self::new(&people))
            } else {
                None
            }
        } else if event.kind == EventKind::DmChat {
            // unwrapped rumor
            let mut people: Vec<PublicKey> = event.people().iter().map(|(pk, _, _)| *pk).collect();
            people.push(event.pubkey); // include author too
            people.retain(|p| *p != my_pubkey);
            Some(Self::new(&people))
        } else {
            None
        }
    }
}

/// Data about a DM channel such as when the latest message occurred, how many massages
/// it has, and how many are unread.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct DmChannelData {
    pub dm_channel: DmChannel,
    pub latest_message_created_at: Unixtime,
    pub latest_message_content: Option<String>,
    pub message_count: usize,
    pub unread_message_count: usize,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::test_storage;
    use nostr_types::{Identity, PreEvent, PrivateKey, Tag};

    /// A private message from `sender` to `partner`.
    fn message(sender: PublicKey, partner: PublicKey, created: i64) -> PreEvent {
        PreEvent {
            pubkey: sender,
            created_at: Unixtime(created),
            kind: EventKind::DmChat,
            tags: vec![Tag::new(&["p", partner.as_hex_string().as_str()])],
            content: "a private message".to_owned(),
        }
    }

    #[tokio::test]
    async fn own_private_messages_are_not_counted_as_unread() {
        let storage = test_storage();
        let me = PrivateKey::generate();
        let my_pubkey = me.public_key();
        GLOBALS.identity.set_private_key(me, "").unwrap();
        let other = Identity::from_private_key(PrivateKey::generate(), "", 1).unwrap();
        let other_pubkey = other.public_key().unwrap();

        // what the other side sends us, and the copy we keep of our own answer
        let incoming = other
            .giftwrap(message(other_pubkey, my_pubkey, 2000), my_pubkey)
            .await
            .unwrap();
        let own = GLOBALS
            .identity
            .giftwrap(message(my_pubkey, other_pubkey, 2001), my_pubkey)
            .await
            .unwrap();
        for wrap in [&incoming, &own] {
            storage.write_event(wrap, None).await.unwrap();
        }
        storage.index_unindexed_giftwraps().await.unwrap();

        let channels: Vec<_> = storage
            .dm_channels()
            .await
            .unwrap()
            .into_iter()
            .filter(|data| data.dm_channel.keys() == [other_pubkey])
            .collect();
        assert_eq!(channels.len(), 1);
        assert_eq!(channels[0].message_count, 2);
        assert_eq!(
            channels[0].unread_message_count, 1,
            "our own message must not count as unread"
        );
    }
}
