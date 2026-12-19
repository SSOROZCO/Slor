// Caché en fjall, tomada de src/db.rs de slix-player (cetra3, AGPL-3.0).
// Quedan los keyspaces que Slør usa: tracks y covers.
use anyhow::Result;
use fjall::{Database, KeyspaceCreateOptions, PersistMode};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TrackMeta {
    pub path: PathBuf,
    pub artist: String,
    pub title: String,
    #[allow(dead_code)] // se guarda, como en slix; Slør no lo lee
    pub sample_rate: u32,
    #[allow(dead_code)]
    pub channels: u16,
    pub total_duration_secs: f64,
    pub mtime_secs: i64,
}

#[allow(dead_code)] // lo pide audio.rs; Slør no dibuja forma de onda
pub struct TrackPeaks {
    pub peaks: Vec<f32>,
    pub peaks_max: Vec<f32>,
}

// Estado entre sesiones, como PlayerState de slix-player (keyspace "state").
// Quedan solo los valores que Slør usa.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PlayerState {
    pub volume: f32,
    pub last_folder: Option<PathBuf>,
    pub shuffle: bool,
    pub repeat: u8, // 0 Off, 1 All, 2 One
}

impl Default for PlayerState {
    fn default() -> Self {
        Self { volume: 1.0, last_folder: None, shuffle: false, repeat: 0 }
    }
}

const BINCODE_CONFIG: bincode::config::Configuration<bincode::config::LittleEndian, bincode::config::Varint> =
    bincode::config::standard();

pub struct TrackDatabase {
    db: Database,
    tracks: fjall::Keyspace,
    covers: fjall::Keyspace,
    state: fjall::Keyspace,
}

impl TrackDatabase {
    pub fn open<P: AsRef<Path>>(db_path: P) -> Result<Self> {
        let db = Database::builder(db_path).open()?;
        let tracks = db.keyspace("tracks", KeyspaceCreateOptions::default)?;
        let covers = db.keyspace("covers", KeyspaceCreateOptions::default)?;
        let state = db.keyspace("state", KeyspaceCreateOptions::default)?;
        Ok(Self { db, tracks, covers, state })
    }

    /// Flush all pending writes to disk.
    pub fn persist(&self) -> Result<()> {
        self.db.persist(PersistMode::SyncAll)?;
        Ok(())
    }

    /// Flush memtables to segments and compact, so the write-ahead journals do
    /// not linger on disk between runs. Called on a clean exit.
    pub fn flush_and_compact(&self) -> Result<()> {
        for ks in [&self.tracks, &self.covers] {
            ks.rotate_memtable_and_wait()?;
            ks.major_compact()?;
        }
        self.db.persist(PersistMode::SyncAll)?;
        Ok(())
    }

    /// Store track metadata (cheap; written during a scan).
    pub fn put_meta(&self, meta: &TrackMeta) -> Result<()> {
        let key = meta.path.to_string_lossy().to_string();
        let meta_bytes = bincode::serde::encode_to_vec(meta, BINCODE_CONFIG)?;
        self.tracks.insert(key.as_bytes(), meta_bytes)?;
        Ok(())
    }

    /// Store cover art bytes for a track (cheap; written during a scan).
    pub fn put_cover<P: AsRef<Path>>(&self, path: P, cover_art: &[u8]) -> Result<()> {
        let key = path.as_ref().to_string_lossy().to_string();
        self.covers.insert(key.as_bytes(), cover_art)?;
        Ok(())
    }

    /// Para un archivo que cambió y ya no trae portada.
    pub fn remove_cover<P: AsRef<Path>>(&self, path: P) -> Result<()> {
        let key = path.as_ref().to_string_lossy().to_string();
        self.covers.remove(key.as_bytes())?;
        Ok(())
    }

    pub fn get_track_meta<P: AsRef<Path>>(&self, path: P) -> Result<Option<TrackMeta>> {
        let key = path.as_ref().to_string_lossy().to_string();
        if let Some(value) = self.tracks.get(key.as_bytes())? {
            let (meta, _) = bincode::serde::decode_from_slice::<TrackMeta, _>(&value, BINCODE_CONFIG)?;
            return Ok(Some(meta));
        }
        Ok(None)
    }

    pub fn get_cover_art<P: AsRef<Path>>(&self, path: P) -> Result<Option<Vec<u8>>> {
        let key = path.as_ref().to_string_lossy().to_string();
        if let Some(value) = self.covers.get(key.as_bytes())? {
            return Ok(Some(value.to_vec()));
        }
        Ok(None)
    }

    pub fn get_player_state(&self) -> Result<Option<PlayerState>> {
        if let Some(value) = self.state.get(b"player")? {
            let (state, _) = bincode::serde::decode_from_slice::<PlayerState, _>(&value, BINCODE_CONFIG)?;
            Ok(Some(state))
        } else {
            Ok(None)
        }
    }

    pub fn put_player_state(&self, state: &PlayerState) -> Result<()> {
        let value = bincode::serde::encode_to_vec(state, BINCODE_CONFIG)?;
        self.state.insert(b"player", value)?;
        Ok(())
    }
}
