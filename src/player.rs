// Reproducción: las mismas llamadas a rodio que slix-player (main.rs y app.rs),
// de cetra3, AGPL-3.0.
use crate::{
    audio,
    db::{PlayerState, TrackDatabase, TrackMeta},
    fileinfo, lyrics,
};
use qmetaobject::prelude::*;
use rayon::prelude::*;
use std::{
    ffi::OsString,
    os::unix::ffi::{OsStrExt, OsStringExt},
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicUsize, Ordering},
        Arc,
    },
    time::{Duration, Instant},
};

#[derive(QObject, Default)]
pub struct Player {
    base: qt_base_class!(trait QObject),

    songs: qt_property!(QString; NOTIFY songs_changed),
    songs_changed: qt_signal!(), // solo al cargar una carpeta
    open_folder: qt_method!(fn(&mut self, url: QString)),
    current: qt_property!(i32; NOTIFY changed),
    playing: qt_property!(bool; NOTIFY changed),
    position: qt_property!(f64; NOTIFY changed),
    duration: qt_property!(f64; NOTIFY changed),
    volume: qt_property!(f64; NOTIFY changed),
    changed: qt_signal!(),
    shuffle: qt_property!(bool; NOTIFY changed),
    repeat: qt_property!(i32; NOTIFY changed), // 0 Off, 1 All, 2 One
    toggle_shuffle: qt_method!(fn(&mut self)),
    cycle_repeat: qt_method!(fn(&mut self)),
    history: Vec<usize>, // temas que sonaron antes del actual
    played: Vec<bool>,   // ya sonaron en esta vuelta de Shuffle
    seed: u64,
    cover: qt_property!(QString; NOTIFY cover_changed),
    cover_changed: qt_signal!(),
    lyrics: qt_property!(QString; NOTIFY lyrics_changed),
    lyrics_changed: qt_signal!(),
    info1: qt_property!(QString; NOTIFY info_changed),
    info2: qt_property!(QString; NOTIFY info_changed),
    info_changed: qt_signal!(),

    play_pause: qt_method!(fn(&mut self)),
    play_index: qt_method!(fn(&mut self, i: i32)),
    next: qt_method!(fn(&mut self)),
    prev: qt_method!(fn(&mut self)),
    seek: qt_method!(fn(&mut self, fraction: f64)),
    set_volume: qt_method!(fn(&mut self, v: f64)),
    poll: qt_method!(fn(&mut self)),

    tracks: Vec<TrackMeta>,
    db: Option<Arc<TrackDatabase>>,
    last_folder: Option<PathBuf>,
    dirty: Option<Instant>, // hay ajustes sin guardar (desde cuándo)
    stream: Option<rodio::MixerDeviceSink>,
    sink: Option<rodio::Player>,
}

impl Player {
    pub fn open(folder: Option<&Path>, db: Arc<TrackDatabase>) -> anyhow::Result<Self> {
        let stream = rodio::DeviceSinkBuilder::open_default_sink()
            .map_err(|e| anyhow::anyhow!("Failed to open audio output: {e}"))?;
        let sink = rodio::Player::connect_new(stream.mixer());
        sink.pause();

        // Se lee UNA vez: volumen, Shuffle, Repeat y última carpeta
        let state = db.get_player_state().ok().flatten().unwrap_or_default();
        let volume = (state.volume as f64).clamp(0.0, 1.0);
        sink.set_volume(volume as f32); // sin saved state: 1.0, el valor de slix-player

        let mut player = Player {
            volume,
            shuffle: state.shuffle,
            repeat: (state.repeat as i32).min(2),
            db: Some(db),
            stream: Some(stream),
            sink: Some(sink),
            ..Default::default()
        };
        match (folder, state.last_folder.filter(|p| p.is_dir())) {
            (Some(f), _) => player.load_folder(Some(f))?, // la de la terminal manda
            (None, Some(last)) => {
                if let Err(e) = player.load_folder(Some(&last)) {
                    eprintln!("Failed to open {}: {e}", last.display());
                    player.load_folder(None)?;
                }
            }
            // Sin carpeta, o la última ya no existe (disco desconectado): vacío
            (None, None) => player.load_folder(None)?,
        }
        Ok(player)
    }

    // El único cargador: lo usan el arranque por terminal y el menú
    fn load_folder(&mut self, folder: Option<&Path>) -> anyhow::Result<()> {
        let Some(db) = self.db.clone() else { return Ok(()) };
        let start = Instant::now();
        let paths = match folder {
            // Ruta absoluta: la clave de la caché no depende de dónde se ejecute
            Some(f) => audio::collect_audio_files(&std::path::absolute(f)?)?,
            None => Vec::new(),
        };
        // En paralelo como scan.rs de slix-player; el orden se conserva
        let scanned = AtomicUsize::new(0);
        let tracks: Vec<TrackMeta> = paths
            .par_iter()
            .filter(|p| !is_junk(p))
            .filter_map(|p| cached_or_scan(&db, p, &scanned))
            .collect();
        if let Err(e) = db.persist() {
            eprintln!("Failed to persist cache: {e}");
        }
        eprintln!(
            "{} temas en {:?} ({} leídos del archivo)",
            tracks.len(),
            start.elapsed(),
            scanned.load(Ordering::Relaxed)
        );

        // Una línea por tema: título, duración, artista (separados por tab)
        let clean = |s: &str| s.replace(['\t', '\n'], " ");
        let songs: Vec<String> = tracks
            .iter()
            .map(|t| {
                let secs = t.total_duration_secs as u64;
                format!("{}\t{}:{:02}\t{}", clean(&t.title), secs / 60, secs % 60, clean(&t.artist))
            })
            .collect();

        // Recién acá se cambia el estado: si el escaneo falla, todo sigue igual
        if let Some(sink) = &self.sink {
            sink.pause();
            sink.stop();
        }
        self.tracks = tracks;
        self.songs = songs.join("\n").into();
        self.current = 0;
        self.duration = 0.0;
        self.position = 0.0;
        self.playing = false;
        self.history.clear();
        self.played = vec![false; self.tracks.len()];
        self.cover = QString::default();
        self.lyrics = QString::default();
        self.info1 = QString::default();
        self.info2 = QString::default();
        if let Some(f) = folder {
            self.last_folder = std::path::absolute(f).ok();
            self.save_settings();
        }
        self.songs_changed();
        if !self.load_track(0) {
            self.cover_changed(); // sin temas: vuelve el fiordo
            self.lyrics_changed();
            self.info_changed();
        } // si cargó, queda en pausa
        self.changed();
        Ok(())
    }

    fn open_folder(&mut self, url: QString) {
        let path = url_path(&url.to_string());
        if let Err(e) = self.load_folder(Some(&path)) {
            eprintln!("Failed to open {}: {e}", path.display());
        }
    }

    fn load_track(&mut self, index: usize) -> bool {
        let (Some(sink), Some(track)) = (&self.sink, self.tracks.get(index)) else {
            return false;
        };
        sink.stop();
        let path = &track.path;
        match std::fs::File::open(path) {
            Ok(file) => match rodio::Decoder::try_from(file) {
                Ok(source) => sink.append(source),
                Err(e) => {
                    eprintln!("Failed to decode {}: {e}", path.display());
                    return false;
                }
            },
            Err(e) => {
                eprintln!("Failed to open {}: {e}", path.display());
                return false;
            }
        }
        self.current = index as i32;
        self.duration = track.total_duration_secs;
        self.position = 0.0;
        self.played.resize(self.tracks.len(), false);
        self.played[index] = true;
        self.cover = cover_url(self.db.as_deref(), &track.path).into();
        self.lyrics = lyrics::load(&track.path).into();
        let (info1, info2) = fileinfo::describe(&track.path, track.total_duration_secs);
        self.info1 = info1.into();
        self.info2 = info2.into();
        self.cover_changed();
        self.lyrics_changed();
        self.info_changed();
        true
    }

    fn play_index(&mut self, i: i32) {
        if i >= 0 {
            self.jump(i as usize);
        }
    }

    // Carga y reproduce, sin anotar en el historial
    fn start(&mut self, i: usize) -> bool {
        if !self.load_track(i) {
            return false;
        }
        if let Some(sink) = &self.sink {
            sink.play();
        }
        self.playing = true;
        self.changed();
        true
    }

    // Como start, pero recuerda el tema que se deja
    fn jump(&mut self, i: usize) -> bool {
        let from = self.current as usize;
        let ok = self.start(i);
        if ok && from != i {
            self.history.push(from);
        }
        ok
    }

    // Qué tema sigue. `auto` = terminó solo (no se apretó Next)
    fn following(&mut self, auto: bool) -> Option<usize> {
        let (n, cur) = (self.tracks.len(), self.current as usize);
        if n == 0 {
            return None;
        }
        if !self.shuffle {
            return if cur + 1 < n {
                Some(cur + 1)
            } else {
                (self.repeat == 1).then_some(0)
            };
        }
        if n == 1 {
            return (self.repeat == 1).then_some(0);
        }
        self.played.resize(n, false);
        let mut pool: Vec<usize> = (0..n).filter(|&i| i != cur && !self.played[i]).collect();
        if pool.is_empty() {
            // Ya sonaron todos
            if auto && self.repeat != 1 {
                return None;
            }
            self.reset_round();
            pool = (0..n).filter(|&i| i != cur).collect();
        }
        let r = self.random();
        Some(pool[r % pool.len()])
    }

    fn reset_round(&mut self) {
        self.played = vec![false; self.tracks.len()];
        if let Some(p) = self.played.get_mut(self.current as usize) {
            *p = true;
        }
    }

    // xorshift: alcanza para mezclar temas, sin sumar dependencias
    fn random(&mut self) -> usize {
        if self.seed == 0 {
            self.seed = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(1, |d| d.as_nanos() as u64 | 1);
        }
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        self.seed as usize
    }

    // Ajustes: se marcan al cambiar y se escriben 0,5 s después del último cambio
    fn save_settings(&mut self) {
        self.dirty = None;
        let Some(db) = &self.db else { return };
        let state = PlayerState {
            volume: self.volume as f32,
            last_folder: self.last_folder.clone(),
            shuffle: self.shuffle,
            repeat: self.repeat as u8,
        };
        if let Err(e) = db.put_player_state(&state).and_then(|()| db.persist()) {
            eprintln!("Failed to save settings: {e}");
        }
    }

    fn toggle_shuffle(&mut self) {
        self.dirty = Some(Instant::now());
        self.shuffle = !self.shuffle;
        self.reset_round();
        self.changed();
    }

    fn cycle_repeat(&mut self) {
        self.dirty = Some(Instant::now());
        self.repeat = (self.repeat + 1) % 3;
        self.changed();
    }

    fn play_pause(&mut self) {
        if let Some(sink) = &self.sink {
            if sink.is_paused() {
                sink.play();
            } else {
                sink.pause();
            }
        }
        self.poll();
    }

    fn next(&mut self) {
        if let Some(i) = self.following(false) {
            self.jump(i);
        }
    }

    fn prev(&mut self) {
        if self.shuffle {
            if let Some(i) = self.history.pop() {
                self.start(i);
            }
        } else if self.current > 0 {
            self.jump(self.current as usize - 1);
        }
    }

    fn seek(&mut self, fraction: f64) {
        if let Some(sink) = &self.sink {
            let target = Duration::from_secs_f64(fraction.clamp(0.0, 1.0) * self.duration);
            match sink.try_seek(target) {
                Ok(()) => self.position = target.as_secs_f64(),
                Err(e) => eprintln!("seek error: {e}"),
            }
        }
        self.changed();
    }

    fn set_volume(&mut self, v: f64) {
        if let Some(sink) = &self.sink {
            sink.set_volume(v as f32);
        }
        self.volume = v;
        self.dirty = Some(Instant::now());
        self.changed();
    }

    fn poll(&mut self) {
        if self.dirty.is_some_and(|t| t.elapsed() >= Duration::from_millis(500)) {
            self.save_settings();
        }
        let Some(sink) = &self.sink else { return };
        let (paused, empty) = (sink.is_paused(), sink.empty());
        self.position = sink.get_pos().as_secs_f64().min(self.duration);
        self.playing = !paused && !empty;
        // Avance automático, respetando Repeat y Shuffle
        if !paused && empty && self.duration > 0.0 {
            let next = if self.repeat == 2 {
                Some(self.current as usize)
            } else {
                self.following(true)
            };
            if let Some(i) = next {
                if self.jump(i) {
                    return;
                }
            }
            self.duration = 0.0;
        }
        self.changed();
    }
}

// Archivos AppleDouble (._*) y .DS_Store que deja macOS
fn is_junk(path: &Path) -> bool {
    path.file_name()
        .is_some_and(|n| n.as_bytes().starts_with(b"._") || n.as_bytes() == b".DS_Store")
}

// De fjall si el mtime no cambió; si no, se lee el archivo y se guarda
fn cached_or_scan(db: &TrackDatabase, path: &Path, scanned: &AtomicUsize) -> Option<TrackMeta> {
    // Mismo cálculo de mtime que audio.rs
    let mtime = std::fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_secs() as i64);
    if let Ok(Some(meta)) = db.get_track_meta(path) {
        if meta.mtime_secs == mtime {
            return Some(meta);
        }
    }

    match audio::read_metadata(path) {
        Ok((meta, cover)) => {
            scanned.fetch_add(1, Ordering::Relaxed);
            // La portada primero: si algo se corta, el tema se vuelve a leer
            let saved = match cover {
                Some(bytes) => db.put_cover(path, &bytes),
                None => db.remove_cover(path),
            }
            .and_then(|()| db.put_meta(&meta));
            if let Err(e) = saved {
                eprintln!("Failed to cache {}: {e}", path.display());
            }
            Some(meta)
        }
        Err(e) => {
            eprintln!("Failed to read metadata for {}: {e}", path.display());
            None
        }
    }
}

// Portada: la embebida; si no, una imagen de la carpeta; si no, vacío (fiordo)
fn cover_url(db: Option<&TrackDatabase>, track: &Path) -> String {
    if let Some(bytes) = db.and_then(|db| db.get_cover_art(track).ok().flatten()) {
        return format!("data:image/jpeg;base64,{}", base64(&bytes));
    }
    track.parent().and_then(folder_image).unwrap_or_default()
}

// Prioridad: cover, folder, front y después cualquier .jpg/.png
fn folder_image(dir: &Path) -> Option<String> {
    let best = std::fs::read_dir(dir)
        .ok()?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_file() && !is_junk(p))
        .filter(|p| {
            p.extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("jpg") || e.eq_ignore_ascii_case("png"))
        })
        .min_by_key(|p| {
            let stem = p.file_stem().unwrap_or_default().to_ascii_lowercase();
            let rank = ["cover", "folder", "front"]
                .iter()
                .position(|n| stem == **n)
                .unwrap_or(3);
            (rank, p.clone())
        })?;
    Some(file_url(&std::path::absolute(best).ok()?))
}

// file:///ruta%20con%23símbolos -> ruta en disco
fn url_path(url: &str) -> PathBuf {
    let raw = url.strip_prefix("file://").unwrap_or(url).as_bytes();
    let mut out = Vec::with_capacity(raw.len());
    let mut i = 0;
    while i < raw.len() {
        let hex = raw
            .get(i + 1..i + 3)
            .and_then(|h| std::str::from_utf8(h).ok())
            .and_then(|h| u8::from_str_radix(h, 16).ok());
        match hex {
            Some(byte) if raw[i] == b'%' => {
                out.push(byte);
                i += 3;
            }
            _ => {
                out.push(raw[i]);
                i += 1;
            }
        }
    }
    OsString::from_vec(out).into()
}

fn file_url(path: &Path) -> String {
    let mut url = String::from("file://");
    for &b in path.as_os_str().as_bytes() {
        if b.is_ascii_alphanumeric() || b"/-._~".contains(&b) {
            url.push(b as char);
        } else {
            url.push_str(&format!("%{b:02X}"));
        }
    }
    url
}

fn base64(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for c in data.chunks(3) {
        let n = c.iter().enumerate().fold(0u32, |n, (i, &b)| n | (b as u32) << (16 - 8 * i));
        for i in 0..4 {
            if i <= c.len() {
                out.push(T[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}
