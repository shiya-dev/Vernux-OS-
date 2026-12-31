#include "CoreStatus.h"

#include <QGuiApplication>
#include <QQmlApplicationEngine>
#include <QQmlContext>
#include <QUrl>

int main(int argc, char *argv[])
{
    QGuiApplication app(argc, argv);
    QGuiApplication::setApplicationName("Vernux Shell");

    CoreStatus coreStatus;
    QQmlApplicationEngine engine;
    engine.rootContext()->setContextProperty("coreStatus", &coreStatus);

    const QUrl mainUrl(QStringLiteral("qrc:/qt/qml/Vernux/Shell/qml/Main.qml"));
    QObject::connect(&engine, &QQmlApplicationEngine::objectCreationFailed,
                     &app, [] { QCoreApplication::exit(EXIT_FAILURE); },
                     Qt::QueuedConnection);
    engine.load(mainUrl);

    coreStatus.refresh();
    return app.exec();
}
