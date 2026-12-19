import QtQuick
import QtQuick.Effects

Item {
    id: btn
    property alias d: icon.d
    property alias tint: icon.tint
    property int size: 44
    property color fill: "#1d2228"
    signal clicked()
    implicitWidth: size; implicitHeight: size
    opacity: enabled ? 1 : 0.35
    scale: mouse.pressed ? 0.94 : 1

    Rectangle {
        anchors.fill: parent
        radius: width / 2
        color: mouse.containsMouse ? Qt.lighter(btn.fill, 1.12) : btn.fill
        layer.enabled: true
        layer.effect: MultiEffect {
            shadowEnabled: true; shadowColor: "#000000"
            shadowOpacity: 0.55; shadowBlur: 0.8; shadowVerticalOffset: 6
        }
    }
    Icon { id: icon; anchors.centerIn: parent; size: btn.size * 0.45 }
    MouseArea { id: mouse; anchors.fill: parent; hoverEnabled: true; onClicked: btn.clicked() }
}
