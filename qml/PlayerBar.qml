import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Layouts
import QtQuick.Effects

Item {
    implicitHeight: 84
    function mmss(s) {
        return Math.floor(s / 60) + ":" + String(Math.floor(s % 60)).padStart(2, "0")
    }
    Rectangle {
        anchors.fill: parent; radius: 24; color: "#e6191e23"
        layer.enabled: true
        layer.effect: MultiEffect {
            shadowEnabled: true; shadowColor: "#000000"
            shadowOpacity: 0.6; shadowBlur: 1.0; shadowVerticalOffset: 8
        }
    }
    component Line: Slider {
        id: s
        implicitHeight: 20
        background: Rectangle {
            y: (s.height - height) / 2; width: s.width; height: 3; radius: 2; color: "#2effffff"
            Rectangle { width: s.visualPosition * parent.width; height: 3; radius: 2; color: "#a9ccd9" }
        }
        handle: Rectangle {
            x: s.visualPosition * (s.width - width); y: (s.height - height) / 2
            width: 9; height: 9; radius: 5; color: "#eef2f4"
        }
    }
    component Flat: Icon {
        property bool on: false
        signal clicked()
        tint: on ? "#8fdcf0" : "#c9d3da"
        MouseArea { anchors.fill: parent; anchors.margins: -8; onClicked: parent.clicked() }
    }

    RowLayout {
        anchors.fill: parent; anchors.leftMargin: 24; anchors.rightMargin: 24
        spacing: 18
        Flat { d: "M4 9h4l5-4v14l-5-4H4zM16 9a4 4 0 0 1 0 6" }
        Line { value: player.volume; Layout.preferredWidth: 90
               onMoved: player.set_volume(value) }
        Flat { d: "M3 7h4l10 10h4M3 17h4L17 7h4M18 4l3 3-3 3M18 14l3 3-3 3"
               on: player.shuffle; onClicked: player.toggle_shuffle() }
        Flat { d: "M6 5v14M19 5L9 12l10 7z"; onClicked: player.prev() }
        FloatButton {
            property bool playing: player.playing
            size: 56; fill: "#e9eef1"; tint: "#121417"
            d: playing ? "M9 6v12M15 6v12" : "M8 5l11 7-11 7z"
            onClicked: player.play_pause()
        }
        Flat { d: "M18 5v14M5 5l10 7-10 7z"; onClicked: player.next() }
        Flat {
            property int mode: player.repeat   // 0 Off, 1 All, 2 One
            on: mode > 0
            d: "M4 12V9a3 3 0 0 1 3-3h13M17 3l3 3-3 3M20 12v3a3 3 0 0 1-3 3H4M7 21l-3-3 3-3"
               + (mode === 2 ? "M11 10.5l1.5-1v5" : "")
            onClicked: player.cycle_repeat()
        }
        Text { text: mmss(player.position); color: "#9aa6af"; font.pixelSize: 12 }
        Line {
            id: progress
            Layout.fillWidth: true
            onPressedChanged: if (!pressed) player.seek(value)
            Binding on value {
                when: !progress.pressed
                value: player.duration > 0 ? player.position / player.duration : 0
            }
        }
        Text { text: "-" + mmss(Math.max(0, player.duration - player.position)); color: "#9aa6af"; font.pixelSize: 12 }
        // LISTA y ONDA/CAST (ocultos): todavía no hacen nada. Quedan para quien
        // quiera implementarlos; descomentar al darles una función.
        // Flat { d: "M8 6h12M8 12h12M8 18h12M4 6h.01M4 12h.01M4 18h.01" }
        // Flat { d: "M3 10v4M7 6v12M11 9v6M15 4v16M19 8v8" }
    }
}
