import QtQuick
import QtQuick.Controls.Basic

Rectangle {
    property string lyrics
    property bool open: false
    radius: 16; color: "#f2181c21"
    opacity: open ? 1 : 0
    visible: opacity > 0
    Behavior on opacity { NumberAnimation { duration: 180 } }
    onLyricsChanged: scroll.contentItem.contentY = 0 // tema nuevo: desde arriba
    MouseArea { anchors.fill: parent }
    ScrollView {
        id: scroll
        anchors.fill: parent; anchors.margins: 24
        clip: true
        Text {
            width: scroll.availableWidth
            text: lyrics; textFormat: Text.PlainText; color: "#dfe6ea"; font.pixelSize: 17
            lineHeight: 1.5; wrapMode: Text.Wrap
        }
    }
}
