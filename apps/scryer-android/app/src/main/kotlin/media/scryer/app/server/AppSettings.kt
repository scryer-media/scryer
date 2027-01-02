package media.scryer.app.server

import android.content.Context
import android.content.SharedPreferences
import androidx.core.content.edit
import media.scryer.app.core.Look

/** What the app keeps between runs. Nothing secret is stored here. */
class AppSettings(context: Context) {
    private val prefs: SharedPreferences = context.getSharedPreferences("scryer", Context.MODE_PRIVATE)

    /** A box that runs the library is expected to come back after a power cut. */
    var startOnBoot: Boolean
        get() = prefs.getBoolean(KEY_START_ON_BOOT, true)
        set(value) = prefs.edit { putBoolean(KEY_START_ON_BOOT, value) }

    /** Set while the person wants the server running; cleared when they stop it. */
    var wantsRunning: Boolean
        get() = prefs.getBoolean(KEY_WANTS_RUNNING, false)
        set(value) = prefs.edit { putBoolean(KEY_WANTS_RUNNING, value) }

    var firstRunDone: Boolean
        get() = prefs.getBoolean(KEY_FIRST_RUN_DONE, false)
        set(value) = prefs.edit { putBoolean(KEY_FIRST_RUN_DONE, value) }

    /** Set once the person has answered the storage question, either way. */
    var storageDecided: Boolean
        get() = prefs.getBoolean(KEY_STORAGE_DECIDED, false)
        set(value) = prefs.edit { putBoolean(KEY_STORAGE_DECIDED, value) }

    /** The colours Scryer's page was last seen in, so the app's own screens open in them. */
    var look: Look
        get() = prefs.getString(KEY_LOOK, null)?.let { Look.parse(it) } ?: Look.DEFAULT
        set(value) = prefs.edit { putString(KEY_LOOK, value.encoded()) }

    private companion object {
        const val KEY_START_ON_BOOT = "start_on_boot"
        const val KEY_WANTS_RUNNING = "wants_running"
        const val KEY_FIRST_RUN_DONE = "first_run_done"
        const val KEY_STORAGE_DECIDED = "storage_decided"
        const val KEY_LOOK = "look"
    }
}
