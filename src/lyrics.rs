// Letra del tema: primero la embebida, después el .lrc de al lado. Solo local.
use std::path::Path;
use symphonia::core::{
    formats::FormatOptions,
    io::MediaSourceStream,
    meta::{MetadataOptions, MetadataRevision, StandardTagKey},
    probe::Hint,
};

/// Devuelve la letra lista para mostrar, o vacío si no hay.
pub fn load(track: &Path) -> String {
    let text = embedded(track).map(|t| clean(&t)).unwrap_or_default();
    if !text.is_empty() {
        return text;
    }
    sidecar(track).map(|t| clean(&t)).unwrap_or_default()
}

// Se abre igual que en audio.rs, pero solo para leer el tag de letra
fn embedded(path: &Path) -> Option<String> {
    let file = std::fs::File::open(path).ok()?;
    let mss = MediaSourceStream::new(Box::new(file), Default::default());
    let mut hint = Hint::new();
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(ext);
    }
    let mut probed = symphonia::default::get_probe()
        .format(&hint, mss, &FormatOptions::default(), &MetadataOptions::default())
        .ok()?;

    // ID3v2 (MP3) llega por el probe
    if let Some(md) = probed.metadata.get() {
        if let Some(text) = md.current().and_then(tag) {
            return Some(text);
        }
    }
    // FLAC, OGG y M4A llegan por el contenedor
    let md = probed.format.metadata();
    let text = md.current().and_then(tag);
    text
}

fn tag(rev: &MetadataRevision) -> Option<String> {
    rev.tags()
        .iter()
        .find(|t| t.std_key == Some(StandardTagKey::Lyrics))
        .map(|t| t.value.to_string())
}

fn sidecar(track: &Path) -> Option<String> {
    let bytes = ["lrc", "LRC"]
        .iter()
        .find_map(|ext| std::fs::read(track.with_extension(ext)).ok())?;
    // UTF-8; si no lo es, Latin-1 (común en .lrc viejos en español)
    Some(String::from_utf8(bytes).unwrap_or_else(|e| e.into_bytes().iter().map(|&b| b as char).collect()))
}

// Quita tiempos y cabeceras LRC; conserva los renglones vacíos entre estrofas
fn clean(text: &str) -> String {
    let text = text
        .trim_start_matches('\u{feff}')
        .trim_matches('\0')
        .replace("\r\n", "\n")
        .replace('\r', "\n");
    let lines: Vec<String> = text.lines().filter_map(clean_line).collect();
    lines.join("\n").trim_matches('\n').to_string()
}

fn clean_line(line: &str) -> Option<String> {
    let mut rest = line.trim();
    while let Some((head, after)) = rest.strip_prefix('[').and_then(|r| r.split_once(']')) {
        if is_time(head) {
            rest = after.trim_start();
            continue;
        }
        let header = head.split_once(':').is_some_and(|(key, _)| {
            ["ar", "ti", "al", "au", "by", "offset", "length", "re", "ve"].contains(&key)
        });
        if header && after.is_empty() {
            return None;
        }
        break; // por ejemplo [Coro]: es parte de la letra
    }

    // Tiempos por palabra: <00:12.34>
    let mut parts = rest.split('<');
    let mut out = parts.next().unwrap_or_default().to_string();
    for part in parts {
        match part.split_once('>') {
            Some((head, after)) if is_time(head) => out.push_str(after),
            _ => {
                out.push('<');
                out.push_str(part);
            }
        }
    }
    Some(out.trim().to_string())
}

fn is_time(s: &str) -> bool {
    s.starts_with(|c: char| c.is_ascii_digit())
        && s.contains(':')
        && s.chars().all(|c| c.is_ascii_digit() || c == ':' || c == '.')
}
