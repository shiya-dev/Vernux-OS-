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
                anchors.fill: parent
                anchors.margins: 24
                spacing: 14

                Label {
                    text: "System status"
                    color: "#ffffff"
                    font.pixelSize: 22
                    font.bold: true
                }

                Label {
                    text: coreStatus.status
                    color: coreStatus.connected ? "#73d6a0" : "#f0b66d"
                    font.pixelSize: 17
                }

                Label {
                    text: "Release phase: " + coreStatus.phase
                    color: "#c4cede"
                }

                Label {
                    text: "Core API: " + coreStatus.apiVersion
                    color: "#c4cede"
                }

                Label {
                    Layout.fillWidth: true
                    wrapMode: Text.WordWrap
                    text: "The shell connects only to the local Vernux Core development API. Privileged system controls are not enabled."
                    color: "#8f9db1"
                }

                Button {
                    text: "Check Core"
                    onClicked: coreStatus.refresh()
                }

                Item { Layout.fillHeight: true }
            }
        }
    }
}
