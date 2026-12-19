import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Layouts

Popup {
    id: pop
    property bool about: false
    parent: Overlay.overlay
    anchors.centerIn: Overlay.overlay
    modal: true; padding: 28; width: 440
    onClosed: about = false
    Overlay.modal: Rectangle { color: "#a6000000" }
    background: Rectangle { radius: 22; color: "#f2181c21"; border.color: "#22ffffff" }

    component Rich: Text {
        textFormat: Text.StyledText
        wrapMode: Text.Wrap
        Layout.fillWidth: true
        color: "#a7b3bc"; linkColor: "#8fb8c8"; font.pixelSize: 14; lineHeight: 1.35
        onLinkActivated: link => Qt.openUrlExternally(link)
        MouseArea {
            anchors.fill: parent; acceptedButtons: Qt.NoButton
            cursorShape: parent.hoveredLink ? Qt.PointingHandCursor : Qt.ArrowCursor
        }
    }

    contentItem: ColumnLayout {
        spacing: 14

        // Configuración
        Text { visible: !pop.about; text: "Configuración"; color: "#ffffff"
               font.pixelSize: 22; font.weight: Font.DemiBold }
        Rectangle {
            id: aboutBtn
            visible: !pop.about
            Layout.fillWidth: true; implicitHeight: 44; radius: 14
            color: aboutHover.containsMouse ? "#1effffff" : "#10ffffff"
            Text { anchors.verticalCenter: parent.verticalCenter; x: 16
                   text: "Acerca de"; color: "#eef2f4"; font.pixelSize: 14 }
            Text { anchors.verticalCenter: parent.verticalCenter; anchors.right: parent.right
                   anchors.rightMargin: 16; text: "›"; color: "#6f7b85"; font.pixelSize: 18 }
            MouseArea { id: aboutHover; anchors.fill: parent; hoverEnabled: true
                        onClicked: pop.about = true }
        }

        // Acerca de
        Text { visible: pop.about; text: "‹ Volver"; color: "#8fb8c8"; font.pixelSize: 13
               MouseArea { anchors.fill: parent; anchors.margins: -6; onClicked: pop.about = false } }
        Text { visible: pop.about; text: "Slør v1.0.0"; color: "#ffffff"
               font.pixelSize: 26; font.weight: Font.DemiBold }
        Rich { visible: pop.about
               text: "Reproductor de audio de alta fidelidad diseñado para ser ligero y directo." }
        Rich { visible: pop.about
               text: 'Motor basado en <a href="https://github.com/cetra3/slix-player">slix-player</a> de cetra3 · Licencia <a href="https://www.gnu.org/licenses/agpl-3.0.html">AGPL-3.0</a>' }
        Text { visible: pop.about; text: "Tecnologías"; color: "#eef2f4"
               font.pixelSize: 14; font.weight: Font.DemiBold; Layout.topMargin: 6 }
        Rich { visible: pop.about
               text: '<a href="https://www.rust-lang.org">Rust</a> · <a href="https://www.qt.io">Qt 6 / QML</a> · <a href="https://github.com/RustAudio/rodio">rodio</a> · <a href="https://github.com/pdeljanov/Symphonia">Symphonia</a> · <a href="https://github.com/fjall-rs/fjall">fjall</a>' }
        Rich { visible: pop.about; Layout.topMargin: 6
               text: 'Mantiene: <a href="https://github.com/SSOROZCO">Sergio Sebastián Orozco</a>' }
    }
}
