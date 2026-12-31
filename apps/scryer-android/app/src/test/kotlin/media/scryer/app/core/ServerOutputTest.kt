package media.scryer.app.core

import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class ServerOutputTest {
    @Test
    fun onlyTheWholeLineSaysTheServerHoldsItsAddress() {
        assertTrue(ServerOutput.isBound("SCRYER_DEVICE_SERVER_BOUND"))
        for (line in listOf("", " SCRYER_DEVICE_SERVER_BOUND", "SCRYER_DEVICE_SERVER_BOUND 8080", "INFO SCRYER_DEVICE_SERVER_BOUND", "scryer_device_server_bound")) {
            assertFalse(line, ServerOutput.isBound(line))
        }
    }

    @Test
    fun theLineIsReadAmongLogLines() {
        val reader = LineReader("{\"level\":\"INFO\"}\nSCRYER_DEVICE_SERVER_BOUND\nafter\n".byteInputStream(), 1024)
        val bound = generateSequence { reader.next() }.map { ServerOutput.isBound(it.text) }.toList()
        assertTrue(bound == listOf(false, true, false))
    }
}
