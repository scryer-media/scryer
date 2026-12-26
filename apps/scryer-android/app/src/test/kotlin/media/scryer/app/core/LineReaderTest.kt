package media.scryer.app.core

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class LineReaderTest {
    @Test
    fun aLineOverTheBoundIsDroppedAndTheNextOneIsRead() {
        val reader = LineReader("short\n${"x".repeat(64)}\nafter\r\nlast".byteInputStream(), 16)
        assertEquals(LineReader.Line("short", false), reader.next())
        assertEquals(LineReader.Line("", true), reader.next())
        assertEquals(LineReader.Line("after", false), reader.next())
        assertEquals(LineReader.Line("last", false), reader.next())
        assertNull(reader.next())
    }
}
