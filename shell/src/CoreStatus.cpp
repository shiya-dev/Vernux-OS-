#include "CoreStatus.h"

#include <QJsonDocument>
#include <QJsonObject>
#include <QNetworkReply>
#include <QNetworkRequest>
#include <QNetworkProxy>
#include <QUrl>
#include <QTimer>

CoreStatus::CoreStatus(QObject *parent)
    : QObject(parent)
{
    m_network.setProxy(QNetworkProxy::NoProxy);
}

QString CoreStatus::status() const { return m_status; }
QString CoreStatus::phase() const { return m_phase; }
QString CoreStatus::apiVersion() const { return m_apiVersion; }
bool CoreStatus::connected() const { return m_connected; }

void CoreStatus::setUnavailable(const QString &reason)
{
    m_connected = false;
    m_status = reason;
    m_phase = QStringLiteral("Unavailable");
    m_apiVersion = QStringLiteral("—");
    emit changed();
}

void CoreStatus::refresh()
{
    if (m_reply)
        return;

    QNetworkRequest request(QUrl(QStringLiteral("http://127.0.0.1:8787/v1/system/info")));
    request.setHeader(QNetworkRequest::UserAgentHeader, QStringLiteral("VernuxShell/0.1"));
    request.setAttribute(QNetworkRequest::RedirectPolicyAttribute,
                         QNetworkRequest::ManualRedirectPolicy);
    m_reply = m_network.get(request);
    QNetworkReply *activeReply = m_reply;
    QTimer::singleShot(3000, activeReply, [activeReply]() {
        if (activeReply->isRunning())
            activeReply->abort();
    });
    connect(m_reply, &QNetworkReply::finished, this, [this]() {
        QNetworkReply *reply = m_reply;
        m_reply = nullptr;
        if (!reply)
            return;

        const auto error = reply->error();
        const QByteArray payload = reply->readAll();
        reply->deleteLater();

        if (error != QNetworkReply::NoError) {
            setUnavailable(QStringLiteral("Core offline"));
            return;
        }

        QJsonParseError parseError{};
        const QJsonDocument document = QJsonDocument::fromJson(payload, &parseError);
        if (parseError.error != QJsonParseError::NoError || !document.isObject()) {
            setUnavailable(QStringLiteral("Invalid Core response"));
            return;
        }

        const QJsonObject object = document.object();
        if (object.value(QStringLiteral("os_name")).toString() != QStringLiteral("Vernux OS")) {
            setUnavailable(QStringLiteral("Unexpected Core identity"));
            return;
        }

        m_connected = true;
        m_status = QStringLiteral("Connected");
        m_phase = object.value(QStringLiteral("phase")).toString(QStringLiteral("Unknown"));
        m_apiVersion = object.value(QStringLiteral("api_version")).toString(QStringLiteral("Unknown"));
        emit changed();
    });
}
