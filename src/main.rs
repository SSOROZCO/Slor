#[allow(dead_code)] // audio.rs es el original; Slør no usa todo
mod audio;
mod db;
mod fileinfo;
mod lyrics;
mod player;
mod resources;

use qmetaobject::prelude::*;
use std::sync::Arc;

fn main() -> anyhow::Result<()> {
    let folder = std::env::args_os().nth(1).map(std::path::PathBuf::from);
    // Misma ubicación que slix-player, con carpeta propia
    let db_dir = dirs::state_dir()
        .or_else(dirs::data_local_dir)
        .ok_or_else(|| anyhow::anyhow!("could not determine data directory"))?
        .join("slor");
    std::fs::create_dir_all(&db_dir)?;
    eprintln!("reading db from {}", db_dir.display());
    let db = Arc::new(db::TrackDatabase::open(db_dir.join("slor.db"))?);

    // Declarado antes que el motor QML para que viva más que él
    let player = QObjectBox::new(player::Player::open(folder.as_deref(), db.clone())?);
    let mut engine = QmlEngine::new();
    engine.set_object_property("player".into(), player.pinned());
    resources::register_resources();
    engine.load_file("qrc:/qml/Main.qml".into());
    engine.exec();

    // Al salir, como slix-player
    if let Err(e) = db.flush_and_compact() {
        eprintln!("Failed to flush database on exit: {e}");
        let _ = db.persist();
    }
    Ok(())
}
