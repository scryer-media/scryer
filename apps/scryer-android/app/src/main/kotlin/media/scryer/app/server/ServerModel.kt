package media.scryer.app.server

import android.os.Looper

enum class Phase { STOPPED, STARTING, RUNNING, STOPPING, RESTARTING, FAILED }

/** Why the server is not running, or why its last run ended on its own. */
sealed interface ServerFault {
    /** The app was built without the server. */
    data object MissingBinary : ServerFault

    /** Android's trusted certificates could not be read. */
    data object Certificates : ServerFault

    /** The process could not be started. */
    data object StartFailed : ServerFault

    /** The process ended on its own; it is started again. */
    data class Exited(val status: Int) : ServerFault

    /** The process kept ending, so the service stopped trying. */
    data class GaveUp(val status: Int) : ServerFault
}

/** Everything the screens and the notification show about the server, in one value. */
data class ServerState(
    val phase: Phase = Phase.STOPPED,
    /** `http://127.0.0.1:port` once the server answers. */
    val origin: String? = null,
    /** `http://address:port` when another device on the network can reach the server. */
    val networkOrigin: String? = null,
    val fault: ServerFault? = null,
    val restartInMs: Long? = null,
    /** The server's last lines of output, shown when it failed. */
    val recentLog: List<String> = emptyList(),
) {
    val ready: Boolean get() = phase == Phase.RUNNING && origin != null
    val running: Boolean get() = phase != Phase.STOPPED && phase != Phase.FAILED
}

/**
 * The one observable home of app state. Every read and write happens on the
 * main thread; listeners hear each change once, in order.
 */
class ServerModel {
    fun interface Listener {
        fun onChanged(state: ServerState)
    }

    var state = ServerState()
        private set

    /**
     * The secret the running server was started with, for this app's screen.
     * Kept out of [state] so it is never compared, logged or shown. Written
     * by the thread that starts the server, read by the main thread.
     */
    @Volatile
    var deviceSecret: String? = null

    private val listeners = LinkedHashSet<Listener>()

    fun update(transform: (ServerState) -> ServerState) {
        checkMain()
        val next = transform(state)
        if (next == state) return
        state = next
        for (listener in listeners.toList()) listener.onChanged(next)
    }

    fun observe(listener: Listener) {
        checkMain()
        listeners += listener
        listener.onChanged(state)
    }

    fun forget(listener: Listener) {
        listeners -= listener
    }

    private fun checkMain() {
        check(Looper.myLooper() == Looper.getMainLooper()) { "ServerModel is main-thread only" }
    }
}
