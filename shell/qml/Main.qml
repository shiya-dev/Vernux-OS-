import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

ApplicationWindow {
    visible: true
    width: 420
    height: 860
    title: "Vernux"
    color: "#10151f"

    ColumnLayout {
        anchors.fill: parent
        anchors.margins: 24
        spacing: 18

        Label {
            text: "VERNUX"
            color: "#f2f5fa"
            font.pixelSize: 30
            font.bold: true
        }

        Label {
            text: "A new mobile Linux experience"
            color: "#aab6c8"
            font.pixelSize: 15
        }

        Rectangle {
            Layout.fillWidth: true
            Layout.fillHeight: true
            radius: 24
            color: "#1a2433"
            ColumnLayout {
                anchors.centerIn: parent
                Label {
                    Layout.alignment: Qt.AlignHCenter
                    text: "Welcome"
                    color: "#ffffff"
                    font.pixelSize: 25
                }
                Label {
                    Layout.alignment: Qt.AlignHCenter
                    text: "Vernux shell development build"
                    color: "#aab6c8"
                }
            }
        }
    }
}
