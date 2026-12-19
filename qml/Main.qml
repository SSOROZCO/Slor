import QtQuick
import QtQuick.Layouts
import QtQuick.Effects
import QtQuick.Controls.Basic
import QtQuick.Dialogs

Window {
    id: win
    width: 1240; height: 720
    minimumWidth: 1100; minimumHeight: 660
    visible: true; title: "Slør"; color: "#121417"
    property url art: player.cover !== "" ? player.cover : Qt.resolvedUrl("../assets/portada.png")

    Timer { interval: 200; running: true; repeat: true; onTriggered: player.poll() }

    FolderDialog {
        id: folderDialog
        title: "Abrir carpeta"
        // callLater: el diálogo se cierra antes de empezar a escanear
        onAccepted: Qt.callLater(() => player.open_folder(folderDialog.selectedFolder.toString()))
    }

    // Fondo: la portada borrosa, muy sutil, bajo un degradado de fiordo
    Image { id: back; source: win.art; sourceSize: Qt.size(256, 256); visible: false }
    MultiEffect {
        source: back; anchors.fill: parent
        blurEnabled: true; blur: 1.0; blurMax: 64; opacity: 0.22
        autoPaddingEnabled: false
    }
    Rectangle {
        anchors.fill: parent
        gradient: Gradient {
            GradientStop { position: 0; color: "#33203444" }
            GradientStop { position: 1; color: "#e6121417" }
        }
    }

    ColumnLayout {
        anchors.fill: parent; anchors.margins: 28
        spacing: 36
        RowLayout {
            Layout.fillWidth: true; Layout.fillHeight: true
            spacing: 32

            CoverView { art: win.art; Layout.preferredWidth: Math.min(380, win.width * 0.29)
                        Layout.preferredHeight: width; Layout.alignment: Qt.AlignVCenter }

            ColumnLayout {
                Layout.preferredWidth: 250; Layout.maximumWidth: 250
                Layout.alignment: Qt.AlignVCenter
                spacing: 12
                Text { text: "REPRODUCIENDO AHORA"; color: "#8fb8c8"
                       font.pixelSize: 11; font.letterSpacing: 2.5 }
                Text { text: (list.songs[list.current] || ["Sin música"])[0]; color: "#ffffff"
                       font.pixelSize: 38; font.weight: Font.DemiBold
                       wrapMode: Text.Wrap; Layout.fillWidth: true }
                Text { text: (list.songs[list.current] || ["", "", ""])[2]; color: "#a7b3bc"; font.pixelSize: 15
                       elide: Text.ElideRight; Layout.fillWidth: true }
                Column {
                    spacing: 8
                    Repeater {
                        // Datos reales del archivo; una línea vacía no se dibuja
                        model: [player.info1, player.info2]
                        Rectangle {
                            required property string modelData
                            visible: modelData !== ""
                            width: label.implicitWidth + 22; height: 26; radius: 13
                            color: "#10ffffff"; border.color: "#22ffffff"
                            Text { id: label; anchors.centerIn: parent; text: modelData
                                   color: "#c9d3da"; font.pixelSize: 10; font.letterSpacing: 1 }
                        }
                    }
                }
            }

            Item {
                Layout.fillWidth: true; Layout.fillHeight: true
                SongList { id: list; anchors.fill: parent }
                LyricsPanel {
                    id: panel
                    anchors.fill: parent
                    lyrics: player.lyrics
                    onLyricsChanged: if (!lyrics) open = false
                }
            }

            ColumnLayout {
                Layout.alignment: Qt.AlignVCenter
                spacing: 18
                FloatButton { d: "M4 6h16M4 10h11M4 14h16M4 18h9"; enabled: panel.lyrics !== ""
                              onClicked: panel.open = !panel.open }
                FloatButton {
                    d: "M5 12h.01M12 12h.01M19 12h.01"
                    onClicked: menu.open()
                    Menu {
                        id: menu
                        x: -width - 12
                        width: 190; padding: 6
                        background: Rectangle { implicitWidth: 190; radius: 14
                            color: "#f2181c21"; border.color: "#22ffffff" }
                        MenuItem {
                            id: openItem
                            text: "Abrir carpeta…"
                            implicitHeight: 38
                            contentItem: Text { text: openItem.text; color: "#eef2f4"; font.pixelSize: 14
                                                leftPadding: 8; verticalAlignment: Text.AlignVCenter }
                            background: Rectangle { radius: 9
                                color: openItem.highlighted ? "#1effffff" : "transparent" }
                            onTriggered: folderDialog.open()
                        }
                        MenuItem {
                            id: settingsItem
                            text: "Configuración"
                            implicitHeight: 38
                            contentItem: Text { text: settingsItem.text; color: "#eef2f4"; font.pixelSize: 14
                                                leftPadding: 8; verticalAlignment: Text.AlignVCenter }
                            background: Rectangle { radius: 9
                                color: settingsItem.highlighted ? "#1effffff" : "transparent" }
                            onTriggered: settings.open()
                        }
                    }
                    SettingsPanel { id: settings }
                }
            }
        }
        PlayerBar { Layout.fillWidth: true }
    }
}
