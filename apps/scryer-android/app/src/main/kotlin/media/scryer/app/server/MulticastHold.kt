package media.scryer.app.server

import android.app.Activity
import android.app.ActivityManager
import android.app.Application
import android.net.wifi.WifiManager
import android.os.Bundle
import media.scryer.app.ScryerApplication

/**
 * Keeps Wi-Fi from dropping multicast, which Android does unless an app holds
 * this lock. The search for file servers asks for answers sent straight to
 * it, and those get through without the lock. Ethernet drops nothing, and a
 * device without Wi-Fi has no lock to hold.
 *
 * A television holds it while the server answers. Any other device may be on
 * its battery and holds it only while the app's window is shown as well.
 * It follows the shared model, so every way the server stops releases it.
 * Main thread only.
 */
class MulticastHold(private val app: ScryerApplication) {
    private val lock: WifiManager.MulticastLock? =
        app.getSystemService(WifiManager::class.java)?.createMulticastLock(TAG)?.apply { setReferenceCounted(false) }

    private var ready = false

    /** Null until the window has been shown or hidden since this began. */
    private var windowShown: Boolean? = null

    private val listener = ServerModel.Listener { state ->
        ready = state.ready
        apply()
    }

    private val windows = object : Application.ActivityLifecycleCallbacks {
        override fun onActivityStarted(activity: Activity) = shown(true)
        override fun onActivityStopped(activity: Activity) = shown(false)
        override fun onActivityCreated(activity: Activity, savedInstanceState: Bundle?) = Unit
        override fun onActivityResumed(activity: Activity) = Unit
        override fun onActivityPaused(activity: Activity) = Unit
        override fun onActivitySaveInstanceState(activity: Activity, outState: Bundle) = Unit
        override fun onActivityDestroyed(activity: Activity) = Unit
    }

    init {
        if (!app.isTv) app.registerActivityLifecycleCallbacks(windows)
        app.model.observe(listener)
    }

    fun close() {
        app.model.forget(listener)
        app.unregisterActivityLifecycleCallbacks(windows)
        ready = false
        apply()
    }

    private fun shown(now: Boolean) {
        windowShown = now
        apply()
    }

    private fun apply() {
        val held = lock ?: return
        val wanted = ready && (app.isTv || (windowShown ?: inFront()))
        if (wanted == held.isHeld) return
        if (wanted) held.acquire() else held.release()
    }

    /** The window is often shown before the service that owns this begins. */
    private fun inFront(): Boolean {
        val process = ActivityManager.RunningAppProcessInfo()
        ActivityManager.getMyMemoryState(process)
        return process.importance == ActivityManager.RunningAppProcessInfo.IMPORTANCE_FOREGROUND
    }

    private companion object {
        const val TAG = "scryer-discovery"
    }
}
