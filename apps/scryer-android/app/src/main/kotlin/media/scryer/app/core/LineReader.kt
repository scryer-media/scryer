package media.scryer.app.core

import java.io.ByteArrayOutputStream
import java.io.InputStream

/**
 * Reads newline-terminated UTF-8 lines with a byte bound.
 *
 * A line longer than the bound is consumed to its end and reported as
 * [Line.overlong] with no text, so one runaway write cannot grow memory.
 */
class LineReader(private val input: InputStream, private val maxBytes: Int) {
    data class Line(val text: String, val overlong: Boolean)

    private val buffer = ByteArray(8192)
    private var start = 0
    private var end = 0
    private val pending = ByteArrayOutputStream()
    private var discarding = false

    /** The next line, or null at end of stream. A final unterminated line is returned. */
    fun next(): Line? {
        while (true) {
            if (start == end) {
                val read = input.read(buffer)
                if (read < 0) return finishAtEof()
                start = 0
                end = read
                continue
            }
            var newline = -1
            for (i in start until end) {
                if (buffer[i] == '\n'.code.toByte()) {
                    newline = i
                    break
                }
            }
            val stop = if (newline >= 0) newline else end
            append(start, stop)
            start = if (newline >= 0) newline + 1 else end
            if (newline >= 0) return take()
        }
    }

    private fun append(from: Int, to: Int) {
        if (discarding) return
        val length = to - from
        if (pending.size() + length > maxBytes) {
            discarding = true
            pending.reset()
        } else {
            pending.write(buffer, from, length)
        }
    }

    private fun take(): Line {
        val line = if (discarding) Line("", true) else Line(decode(), false)
        pending.reset()
        discarding = false
        return line
    }

    private fun finishAtEof(): Line? {
        if (!discarding && pending.size() == 0) return null
        return take()
    }

    private fun decode(): String {
        val text = pending.toString(Charsets.UTF_8.name())
        return if (text.endsWith('\r')) text.dropLast(1) else text
    }
}
