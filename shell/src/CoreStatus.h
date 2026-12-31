#pragma once

#include <QObject>
#include <QNetworkAccessManager>
#include <QPointer>
#include <QString>

class QNetworkReply;

class CoreStatus final : public QObject
{
    Q_OBJECT
    Q_PROPERTY(QString status READ status NOTIFY changed)
    Q_PROPERTY(QString phase READ phase NOTIFY changed)
    Q_PROPERTY(QString apiVersion READ apiVersion NOTIFY changed)
    Q_PROPERTY(bool connected READ connected NOTIFY changed)

public:
    explicit CoreStatus(QObject *parent = nullptr);

    QString status() const;
    QString phase() const;
    QString apiVersion() const;
    bool connected() const;

    Q_INVOKABLE void refresh();

signals:
    void changed();

private:
    void setUnavailable(const QString &reason);

    QNetworkAccessManager m_network;
    QPointer<QNetworkReply> m_reply;
    QString m_status = QStringLiteral("Not checked");
    QString m_phase = QStringLiteral("Unknown");
    QString m_apiVersion = QStringLiteral("Unknown");
    bool m_connected = false;
};
