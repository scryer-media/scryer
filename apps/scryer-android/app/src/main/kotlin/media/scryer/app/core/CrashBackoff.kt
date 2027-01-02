package media.scryer.app.core

/**
 * How the service answers a server that exits without being asked to.
 *
 * Each unexpected exit takes the next delay; once they are spent the service
 * gives up and shows why. A run that stayed up long enough counts as healthy
 * and starts the sequence again.
 */
class CrashBackoff(private val delaysMs: List<Long> = DEFAULT_DELAYS_MS) {
    private var failures = 0

    val attempts: Int get() = failures

    /** The delay before the next start, or null when the service should stop. */
    fun onUnexpectedExit(ranHealthy: Boolean): Long? {
        if (ranHealthy) failures = 0
        if (failures >= delaysMs.size) return null
        return delaysMs[failures++]
    }

    fun reset() {
        failures = 0
    }

    companion object {
        val DEFAULT_DELAYS_MS = listOf(1_000L, 3_000L, 10_000L, 30_000L, 60_000L)

        /** A run that served for this long is healthy. */
        const val HEALTHY_RUN_MS = 120_000L
    }
}
