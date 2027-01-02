package media.scryer.app.server

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import media.scryer.app.R
import media.scryer.app.ui.MainActivity

/** The one ongoing notification a foreground service must show. */
object Notifications {
    const val ID_SERVER = 1
    private const val CHANNEL_SERVER = "server"

    fun createChannel(context: Context) {
        val channel = NotificationChannel(
            CHANNEL_SERVER,
            context.getString(R.string.channel_server),
            NotificationManager.IMPORTANCE_LOW,
        ).apply { setShowBadge(false) }
        context.getSystemService(NotificationManager::class.java).createNotificationChannel(channel)
    }

    fun foreground(context: Context, phase: Phase): Notification {
        val open = PendingIntent.getActivity(
            context,
            0,
            Intent(context, MainActivity::class.java),
            PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
        )
        return Notification.Builder(context, CHANNEL_SERVER)
            .setSmallIcon(R.drawable.ic_stat_scryer)
            .setColor(context.getColor(R.color.notification_accent))
            .setContentTitle(context.getString(R.string.app_name))
            .setContentText(context.getString(text(phase)))
            .setContentIntent(open)
            .setOngoing(true)
            .setOnlyAlertOnce(true)
            .setCategory(Notification.CATEGORY_SERVICE)
            .build()
    }

    fun update(context: Context, phase: Phase) {
        context.getSystemService(NotificationManager::class.java).notify(ID_SERVER, foreground(context, phase))
    }

    private fun text(phase: Phase): Int = when (phase) {
        Phase.RUNNING -> R.string.notice_running
        Phase.STOPPING -> R.string.notice_stopping
        Phase.RESTARTING -> R.string.notice_restarting
        Phase.STARTING, Phase.STOPPED, Phase.FAILED -> R.string.notice_starting
    }
}
