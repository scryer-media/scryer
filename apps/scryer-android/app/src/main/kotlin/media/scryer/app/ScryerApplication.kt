package media.scryer.app

import android.app.Application
import android.app.UiModeManager
import android.content.Context
import android.content.pm.PackageManager
import android.content.res.Configuration
import media.scryer.app.server.AppSettings
import media.scryer.app.server.Notifications
import media.scryer.app.server.ServerModel

class ScryerApplication : Application() {
    lateinit var model: ServerModel
        private set
    lateinit var settings: AppSettings
        private set

    /** Android TV and Google TV: D-pad first, no browser. */
    var isTv: Boolean = false
        private set

    override fun onCreate() {
        super.onCreate()
        isTv = detectTv(this)
        settings = AppSettings(this)
        model = ServerModel()
        Notifications.createChannel(this)
    }

    companion object {
        fun of(context: Context): ScryerApplication = context.applicationContext as ScryerApplication

        private fun detectTv(context: Context): Boolean {
            val uiMode = context.getSystemService(UiModeManager::class.java)
            return uiMode?.currentModeType == Configuration.UI_MODE_TYPE_TELEVISION ||
                context.packageManager.hasSystemFeature(PackageManager.FEATURE_LEANBACK)
        }
    }
}
