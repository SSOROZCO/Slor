import QtQuick
import QtQuick.Effects

Item {
    id: view
    property url art
    implicitHeight: width

    Image { id: img; anchors.fill: parent; source: view.art; visible: false; layer.enabled: true
            sourceSize: Qt.size(800, 800); fillMode: Image.PreserveAspectCrop }
    Rectangle { id: mask; anchors.fill: parent; radius: 18; visible: false; layer.enabled: true }

    // Sombra de color: copia de la portada redondeada, abajo, al 90 % y borrosa
    MultiEffect {
        source: front
        width: parent.width; height: parent.height
        y: 24; scale: 0.9; opacity: 0.9
        blurEnabled: true; blur: 1.0; blurMax: 48
    }
    // Portada nítida, encima
    MultiEffect {
        id: front
        source: img; anchors.fill: parent
        maskEnabled: true; maskSource: mask
        maskThresholdMin: 0.5; maskSpreadAtMin: 1.0
    }
}
