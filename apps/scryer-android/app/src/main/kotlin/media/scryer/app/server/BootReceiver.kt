package media.scryer.app.server

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import media.scryer.app.ScryerApplication

/** Brings the server back after a reboot or an app update, if it was running and the person asked for that. */
class BootReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        if (intent.action != Intent.ACTION_BOOT_COMPLETED && intent.action != Intent.ACTION_MY_PACKAGE_REPLACED) return
        val settings = ScryerApplication.of(context).settings
        if (settings.startOnBoot && settings.wantsRunning) ScryerService.start(context)
    }
}
