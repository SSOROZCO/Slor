// Recursos embebidos en el ejecutable (qml/ y la portada por defecto).
// Se ven como qrc:/qml/Main.qml y qrc:/assets/portada.png, y las rutas
// relativas de los QML ("../assets/portada.png") siguen funcionando.
// Si se agrega un archivo QML nuevo, hay que sumarlo a esta lista.
qmetaobject::qrc!(pub register_resources,
    "qml" as "qml" {
        "Main.qml",
        "CoverView.qml",
        "FloatButton.qml",
        "Icon.qml",
        "LyricsPanel.qml",
        "PlayerBar.qml",
        "SettingsPanel.qml",
        "SongList.qml",
    },
    "assets" as "assets" {
        "portada.png",
    }
);
