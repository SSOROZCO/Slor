import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Layouts

Item {
    id: root
    property int current: player.current
    property var songs: player.songs.split("\n").filter(l => l).map(l => l.split("\t"))

    // Carpeta nueva: buscador limpio
    Connections { target: player; function onSongs_changed() { search.text = "" } }

    ColumnLayout {
        anchors.fill: parent
        spacing: 14

        TextField {
            id: search
            Layout.fillWidth: true
            implicitHeight: 40; leftPadding: 18
            placeholderText: "Buscar canciones, artistas..."
            placeholderTextColor: "#6f7b85"; color: "#eef2f4"
            background: Rectangle { radius: 20; color: "#14ffffff"
                border.color: search.activeFocus ? "#8fb8c8" : "#12ffffff" }
        }
        RowLayout {
            Layout.leftMargin: 12; Layout.rightMargin: 12
            Text { text: "#"; color: "#6f7b85"; Layout.preferredWidth: 30 }
            Text { text: "Título"; color: "#6f7b85"; Layout.fillWidth: true }
            Text { text: "Tiempo"; color: "#6f7b85" }
        }
        ListView {
            Layout.fillWidth: true; Layout.fillHeight: true
            clip: true; model: root.songs
            delegate: Rectangle {
                id: row
                required property int index
                required property var modelData
                property bool active: index === root.current
                property bool fav: false
                property bool match: (modelData[0] + " " + modelData[2]).toLowerCase().includes(search.text.toLowerCase())
                width: ListView.view.width
                height: match ? 50 : 0; visible: match
                radius: 12
                color: active ? "#1effffff" : hover.containsMouse ? "#0cffffff" : "transparent"

                MouseArea { id: hover; anchors.fill: parent; hoverEnabled: true
                            onClicked: player.play_index(row.index) }
                RowLayout {
                    anchors.fill: parent; anchors.leftMargin: 12; anchors.rightMargin: 12
                    Item {
                        Layout.preferredWidth: 30; Layout.preferredHeight: 16
                        Text { visible: !row.active; color: "#6f7b85"
                               text: String(row.index + 1).padStart(2, "0") }
                        Row {
                            visible: row.active; spacing: 2; height: 16
                            Repeater {
                                model: 3
                                Rectangle {
                                    required property int index
                                    width: 3; height: 5; radius: 1; color: "#8fb8c8"
                                    anchors.bottom: parent.bottom
                                    SequentialAnimation on height {
                                        running: row.active && player.playing; loops: Animation.Infinite
                                        NumberAnimation { to: 15; duration: 320 + index * 110 }
                                        NumberAnimation { to: 4; duration: 380 + index * 70 }
                                    }
                                }
                            }
                        }
                    }
                    ColumnLayout {
                        Layout.fillWidth: true; spacing: 1
                        Text { text: row.modelData[0]; color: "#eef2f4"; font.pixelSize: 14
                               elide: Text.ElideRight; Layout.fillWidth: true }
                        Text { text: row.modelData[2]; color: "#6f7b85"; font.pixelSize: 12
                               elide: Text.ElideRight; Layout.fillWidth: true }
                    }
                    Text { text: row.modelData[1]; color: "#9aa6af" }
                    // FAVORITOS (ocultos): Slør se usa por carpetas. Para recuperarlos,
                    // quitar /* */ y devolver Layout.rightMargin: 30 a "Tiempo".
                    /*
                    Icon {
                        size: 16; tint: row.fav ? "#8fb8c8" : "#56616a"
                        d: "M12 20C5 15 3 12 3 8.5a4.5 4.5 0 0 1 9-1 4.5 4.5 0 0 1 9 1C21 12 19 15 12 20z"
                        MouseArea { anchors.fill: parent; onClicked: row.fav = !row.fav }
                    }
                    */
                }
            }
        }
    }
}
