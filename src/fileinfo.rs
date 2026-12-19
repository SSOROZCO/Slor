// Datos reales del archivo que suena, leídos de su cabecera con Symphonia.
// Lo que el archivo no dice, no se muestra ni se inventa.
use std::{
    fs::File,
    io::{Read, Seek, SeekFrom},
    path::Path,
};
use symphonia::core::{
    codecs::*,
    formats::FormatOptions,
    io::MediaSourceStream,
    meta::{MetadataOptions, MetadataRevision, StandardTagKey},
    probe::Hint,
};

const PCM_INT: &[CodecType] = &[
    CODEC_TYPE_PCM_S8, CODEC_TYPE_PCM_U8, CODEC_TYPE_PCM_S16LE, CODEC_TYPE_PCM_S16BE,
    CODEC_TYPE_PCM_U16LE, CODEC_TYPE_PCM_U16BE, CODEC_TYPE_PCM_S24LE, CODEC_TYPE_PCM_S24BE,
    CODEC_TYPE_PCM_U24LE, CODEC_TYPE_PCM_U24BE, CODEC_TYPE_PCM_S32LE, CODEC_TYPE_PCM_S32BE,
    CODEC_TYPE_PCM_U32LE, CODEC_TYPE_PCM_U32BE,
];
const PCM_FLOAT: &[CodecType] = &[
    CODEC_TYPE_PCM_F32LE, CODEC_TYPE_PCM_F32BE, CODEC_TYPE_PCM_F64LE, CODEC_TYPE_PCM_F64BE,
];

/// Las dos líneas de información, p. ej. ("FLAC · 24-bit · 96 kHz", "LOSSLESS · Estéreo · 2024").
/// Cada línea queda vacía si no hay nada verdadero que decir.
pub fn describe(path: &Path, duration_secs: f64) -> (String, String) {
    probe(path, duration_secs).unwrap_or_default()
}

fn probe(path: &Path, duration_secs: f64) -> Option<(String, String)> {
    let file = File::open(path).ok()?;
    let mss = MediaSourceStream::new(Box::new(file), Default::default());
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    let mut hint = Hint::new();
    hint.with_extension(&ext);
    let mut probed = symphonia::default::get_probe()
        .format(&hint, mss, &FormatOptions::default(), &MetadataOptions::default())
        .ok()?;
    let params = probed
        .format
        .tracks()
        .iter()
        .find(|t| t.codec_params.codec != CODEC_TYPE_NULL)?
        .codec_params
        .clone();

    // Año: ID3 llega por el probe; FLAC, OGG y M4A por el contenedor
    let mut year = None;
    if let Some(md) = probed.metadata.get() {
        year = md.current().and_then(find_year);
    }
    if year.is_none() {
        let md = probed.format.metadata();
        year = md.current().and_then(find_year);
    }

    let codec = params.codec;
    let is_pcm = PCM_INT.contains(&codec) || PCM_FLOAT.contains(&codec);
    // (formato, ¿sin pérdida?). Sin pérdida solo si el formato lo es de verdad
    let (format, lossless): (String, Option<bool>) = if codec == CODEC_TYPE_FLAC {
        ("FLAC".into(), Some(true))
    } else if codec == CODEC_TYPE_ALAC {
        ("ALAC".into(), Some(true))
    } else if is_pcm && (ext == "wav" || ext == "aif" || ext == "aiff") {
        (String::from(if ext == "wav" { "WAV" } else { "AIFF" }), Some(true))
    } else if codec == CODEC_TYPE_MP3 {
        ("MP3".into(), Some(false))
    } else if codec == CODEC_TYPE_MP2 {
        ("MP2".into(), Some(false))
    } else if codec == CODEC_TYPE_MP1 {
        ("MP1".into(), Some(false))
    } else if codec == CODEC_TYPE_AAC {
        ("AAC".into(), Some(false))
    } else if codec == CODEC_TYPE_VORBIS {
        ("OGG".into(), Some(false))
    } else if codec == CODEC_TYPE_OPUS {
        ("Opus".into(), Some(false))
    } else if ext.is_empty() {
        return None;
    } else {
        // Otro formato: se nombra por la extensión (DSF, DFF...) y no se clasifica
        (ext.to_ascii_uppercase(), None)
    };

    // ALAC: profundidad, canales y frecuencia salen del "cookie" de 24 bytes
    let cookie = params.extra_data.as_deref().filter(|d| codec == CODEC_TYPE_ALAC && d.len() >= 24);
    let cookie_rate = cookie.map(|c| u32::from_be_bytes([c[20], c[21], c[22], c[23]])).filter(|&r| r > 0);
    let rate = cookie_rate.or(params.sample_rate).filter(|&r| r > 0);
    let channels = params
        .channels
        .map(|c| c.count() as usize)
        .or(cookie.map(|c| c[9] as usize))
        .filter(|&n| n > 0);

    // Primera línea: formato · profundidad (sin pérdida) o kbps (MP3) · frecuencia
    let mut line1 = vec![format.clone()];
    if lossless == Some(true) {
        let bits = params.bits_per_sample.or(cookie.map(|c| c[5] as u32)).filter(|&b| b > 0);
        if let Some(b) = bits {
            line1.push(if PCM_FLOAT.contains(&codec) { format!("{b}-bit float") } else { format!("{b}-bit") });
        }
    } else if codec == CODEC_TYPE_MP3 {
        if let Some(k) = mp3_kbps(path, duration_secs) {
            line1.push(format!("{k} kbps"));
        }
    }
    if let Some(r) = rate {
        line1.push(format!("{} kHz", khz(r)));
    }

    // Segunda línea: calidad · canales · año
    let mut line2 = Vec::new();
    match lossless {
        Some(true) => line2.push("LOSSLESS".to_string()),
        Some(false) => line2.push("LOSSY".to_string()),
        None => {}
    }
    match channels {
        Some(1) => line2.push("Mono".into()),
        Some(2) => line2.push("Estéreo".into()),
        Some(n) => line2.push(format!("{n} canales")),
        None => {}
    }
    if let Some(y) = year {
        line2.push(y.to_string());
    }

    // Una línea de un solo dato ("FLAC") es válida; solo se descarta lo vacío
    Some((line1.join(" · "), line2.join(" · ")))
}

// 44100 -> "44,1"; 96000 -> "96"; 22050 -> "22,05"
fn khz(rate: u32) -> String {
    let (whole, frac) = (rate / 1000, rate % 1000);
    if frac == 0 {
        return whole.to_string();
    }
    let frac = format!("{frac:03}");
    format!("{whole},{}", frac.trim_end_matches('0'))
}

fn find_year(rev: &MetadataRevision) -> Option<u32> {
    [StandardTagKey::Date, StandardTagKey::ReleaseDate].iter().find_map(|key| {
        let tag = rev.tags().iter().find(|t| t.std_key == Some(*key))?;
        let v = tag.value.to_string();
        let digits = v.trim().get(..4)?;
        let y: u32 = digits.parse().ok()?;
        (1000..=2999).contains(&y).then_some(y)
    })
}

// Promedio real: bytes de audio (archivo menos etiquetas ID3) * 8 / duración.
// Symphonia no expone el bitrate; el MP3 sí permite medirlo sin adivinar.
fn mp3_kbps(path: &Path, duration_secs: f64) -> Option<u32> {
    if duration_secs <= 0.0 {
        return None;
    }
    let mut f = File::open(path).ok()?;
    let len = f.metadata().ok()?.len();
    let mut head = [0u8; 10];
    f.read_exact(&mut head).ok()?;
    let mut skip = 0u64;
    if &head[..3] == b"ID3" {
        let size = head[6..10].iter().fold(0u64, |n, &b| (n << 7) | (b & 0x7f) as u64);
        skip = 10 + size + if head[5] & 0x10 != 0 { 10 } else { 0 };
    }
    let mut tail = 0u64;
    if len >= 128 + skip {
        let mut tag = [0u8; 3];
        f.seek(SeekFrom::End(-128)).ok()?;
        f.read_exact(&mut tag).ok()?;
        if &tag == b"TAG" {
            tail = 128;
        }
    }
    let audio = len.checked_sub(skip + tail)?;
    let kbps = (audio as f64 * 8.0 / duration_secs / 1000.0).round();
    (8.0..=640.0).contains(&kbps).then_some(kbps as u32)
}
