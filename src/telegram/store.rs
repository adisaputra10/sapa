//! One account's session: the keys that sign it in, in a database encrypted
//! as the WhatsApp archive is, with its key in the OS keyring.

use std::net::{SocketAddrV4, SocketAddrV6};
use std::path::Path;
use std::sync::{Mutex, MutexGuard, PoisonError};

use grammers_session::types::{
    ChannelState, DcOption, PeerId, PeerInfo, UpdateState, UpdatesState,
};
use grammers_session::{BoxFuture, Session, SessionData};
use rusqlite::{Connection, OptionalExtension, params};

type Result<T> = std::result::Result<T, rusqlite::Error>;

pub(super) struct Store {
    database: Mutex<Connection>,
    /// Peers and update state are fetched again each run, never saved.
    data: Mutex<SessionData>,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Store {
    pub(super) fn open(path: &Path) -> anyhow::Result<Self> {
        Ok(Self::new(crate::archive::open_encrypted(path)?)?)
    }

    fn new(database: Connection) -> Result<Self> {
        database.execute_batch(
            "CREATE TABLE IF NOT EXISTS app (
                 id INTEGER PRIMARY KEY CHECK (id = 0),
                 api_id INTEGER NOT NULL, api_hash TEXT NOT NULL);
             CREATE TABLE IF NOT EXISTS home (
                 id INTEGER PRIMARY KEY CHECK (id = 0), dc INTEGER NOT NULL);
             CREATE TABLE IF NOT EXISTS dc (
                 id INTEGER PRIMARY KEY, ipv4 TEXT NOT NULL,
                 ipv6 TEXT NOT NULL, auth_key BLOB);",
        )?;
        let mut data = SessionData::default();
        if let Some(home) = database
            .query_row("SELECT dc FROM home", [], |row| row.get(0))
            .optional()?
        {
            data.home_dc = home;
        }
        {
            let mut statement = database.prepare("SELECT id, ipv4, ipv6, auth_key FROM dc")?;
            let rows = statement.query_map([], |row| {
                Ok((
                    row.get::<_, i32>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, Option<Vec<u8>>>(3)?,
                ))
            })?;
            for row in rows {
                let (id, ipv4, ipv6, auth_key) = row?;
                let (Ok(ipv4), Ok(ipv6)) =
                    (ipv4.parse::<SocketAddrV4>(), ipv6.parse::<SocketAddrV6>())
                else {
                    continue;
                };
                data.dc_options.insert(
                    id,
                    DcOption {
                        id,
                        ipv4,
                        ipv6,
                        auth_key: auth_key.and_then(|key| key.try_into().ok()),
                    },
                );
            }
        }
        Ok(Self {
            database: Mutex::new(database),
            data: Mutex::new(data),
        })
    }

    pub(super) fn credentials(&self) -> Result<Option<(i32, String)>> {
        lock(&self.database)
            .query_row("SELECT api_id, api_hash FROM app", [], |row| {
                Ok((row.get(0)?, row.get(1)?))
            })
            .optional()
    }

    pub(super) fn set_credentials(&self, api_id: i32, api_hash: &str) -> Result<()> {
        lock(&self.database).execute(
            "INSERT OR REPLACE INTO app (id, api_id, api_hash) VALUES (0, ?1, ?2)",
            params![api_id, api_hash],
        )?;
        Ok(())
    }

    fn save_dc(&self, option: &DcOption) -> Result<()> {
        lock(&self.database).execute(
            "INSERT OR REPLACE INTO dc (id, ipv4, ipv6, auth_key) VALUES (?1, ?2, ?3, ?4)",
            params![
                option.id,
                option.ipv4.to_string(),
                option.ipv6.to_string(),
                option.auth_key.as_ref().map(|key| key.as_slice()),
            ],
        )?;
        Ok(())
    }
}

impl Session for Store {
    type Error = rusqlite::Error;

    fn home_dc_id(&self) -> Result<i32> {
        Ok(lock(&self.data).home_dc)
    }

    fn set_home_dc_id(&self, dc_id: i32) -> BoxFuture<'_, Result<()>> {
        Box::pin(async move {
            lock(&self.data).home_dc = dc_id;
            lock(&self.database).execute(
                "INSERT OR REPLACE INTO home (id, dc) VALUES (0, ?1)",
                params![dc_id],
            )?;
            Ok(())
        })
    }

    fn dc_option(&self, dc_id: i32) -> Result<Option<DcOption>> {
        Ok(lock(&self.data).dc_options.get(&dc_id).cloned())
    }

    fn set_dc_option(&self, dc_option: &DcOption) -> BoxFuture<'_, Result<()>> {
        let option = dc_option.clone();
        Box::pin(async move {
            self.save_dc(&option)?;
            lock(&self.data).dc_options.insert(option.id, option);
            Ok(())
        })
    }

    fn peer(&self, peer: PeerId) -> BoxFuture<'_, Result<Option<PeerInfo>>> {
        Box::pin(async move { Ok(lock(&self.data).peer_infos.get(&peer).cloned()) })
    }

    fn cache_peer(&self, peer: PeerInfo) -> BoxFuture<'_, Result<()>> {
        Box::pin(async move {
            lock(&self.data)
                .peer_infos
                .entry(peer.id())
                .or_insert_with(|| peer.clone())
                .extend_info(&peer);
            Ok(())
        })
    }

    fn updates_state(&self) -> BoxFuture<'_, Result<UpdatesState>> {
        Box::pin(async move { Ok(lock(&self.data).updates_state.clone()) })
    }

    fn set_update_state(&self, update: UpdateState) -> BoxFuture<'_, Result<()>> {
        Box::pin(async move {
            let mut data = lock(&self.data);
            let state = &mut data.updates_state;
            match update {
                UpdateState::All(all) => *state = all,
                UpdateState::Primary { pts, date, seq } => {
                    (state.pts, state.date, state.seq) = (pts, date, seq);
                }
                UpdateState::Secondary { qts } => state.qts = qts,
                UpdateState::Channel { id, pts } => {
                    state.channels.retain(|channel| channel.id != id);
                    state.channels.push(ChannelState { id, pts });
                }
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sign_in_keys_survive_a_restart() {
        let folder = std::env::temp_dir().join(format!("sapa-tg-store-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let path = folder.join("session.db");
        let _ = std::fs::remove_file(&path);

        let store = Store::new(Connection::open(&path).unwrap()).unwrap();
        assert_eq!(store.credentials().unwrap(), None);
        store.set_credentials(7, "hash").unwrap();
        let mut option = store.dc_option(2).unwrap().unwrap();
        option.auth_key = Some([9; 256]);
        store.save_dc(&option).unwrap();
        drop(store);

        let store = Store::new(Connection::open(&path).unwrap()).unwrap();
        assert_eq!(store.credentials().unwrap(), Some((7, "hash".to_owned())));
        assert_eq!(
            store.dc_option(2).unwrap().unwrap().auth_key,
            Some([9; 256])
        );
        drop(store);
        std::fs::remove_dir_all(folder).unwrap();
    }
}
