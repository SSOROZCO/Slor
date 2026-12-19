import QtQuick

Image {
    property string d
    property string tint: "#c9d3da"
    property int size: 20
    width: size; height: size
    sourceSize: Qt.size(size * 2, size * 2)
    source: "data:image/svg+xml;utf8," + encodeURIComponent(
        '<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="'
        + tint + '" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="' + d + '"/></svg>')
}
