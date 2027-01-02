package media.scryer.app.core

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class CrashBackoffTest {
    @Test
    fun delaysAreTakenInOrderThenTheServiceGivesUp() {
        val backoff = CrashBackoff(listOf(1L, 2L))
        assertEquals(1L, backoff.onUnexpectedExit(ranHealthy = false))
        assertEquals(2L, backoff.onUnexpectedExit(ranHealthy = false))
        assertNull(backoff.onUnexpectedExit(ranHealthy = false))
    }

    @Test
    fun aHealthyRunStartsTheSequenceAgain() {
        val backoff = CrashBackoff(listOf(1L, 2L))
        backoff.onUnexpectedExit(ranHealthy = false)
        backoff.onUnexpectedExit(ranHealthy = false)
        assertEquals(1L, backoff.onUnexpectedExit(ranHealthy = true))
    }
}
