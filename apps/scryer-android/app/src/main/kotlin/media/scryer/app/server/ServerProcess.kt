package media.scryer.app.server

import java.io.IOException
import java.io.InputStream
import java.util.concurrent.TimeUnit
import media.scryer.app.core.LineReader
import media.scryer.app.core.ServerOutput

/**
 * One running server process and the threads that read it.
 *
 * Both output streams carry log text. Callbacks run on the reader threads;
 * the owner moves them to its own thread.
 */
class ServerProcess(
    private val process: Process,
    private val events: Events,
) {
    interface Events {
        fun onLog(line: String)

        /** Called once, after the process has exited and its output is drained. */
        fun onExit(status: Int)
    }

    val alive: Boolean get() = process.isAlive

    /**
     * Whether this process has said, on its own output, that it holds its
     * address. Until then whatever answers there may be another program.
     */
    @Volatile
    var bound = false
        private set

    fun start() {
        // The server reads nothing from its input.
        try {
            process.outputStream.close()
        } catch (_: IOException) {
            // Already closed.
        }
        val readers = listOf(
            thread("scryer-stdout") { readOutput(process.inputStream, tellsBound = true) },
            thread("scryer-stderr") { readOutput(process.errorStream, tellsBound = false) },
        )
        thread("scryer-wait") {
            val status = waitUninterruptibly()
            // Deliver the last lines before the exit. A program the server
            // started may still hold the pipes open, so the wait is bounded.
            for (reader in readers) joinUninterruptibly(reader, DRAIN_MS)
            events.onExit(status)
        }
    }

    /**
     * SIGTERM, then a bounded wait for the graceful exit, then SIGKILL.
     * Runs on the caller's thread, which must not be the main thread.
     */
    fun terminate(graceMs: Long) {
        process.destroy()
        val exited = try {
            process.waitFor(graceMs, TimeUnit.MILLISECONDS)
        } catch (_: InterruptedException) {
            Thread.currentThread().interrupt()
            false
        }
        if (!exited) process.destroyForcibly()
    }

    private fun readOutput(stream: InputStream, tellsBound: Boolean) {
        try {
            val reader = LineReader(stream, MAX_LINE_BYTES)
            while (true) {
                val line = reader.next() ?: break
                if (line.overlong) continue
                if (tellsBound && ServerOutput.isBound(line.text)) bound = true else events.onLog(line.text)
            }
        } catch (_: IOException) {
            // The stream closes when the process is destroyed.
        }
    }

    private fun waitUninterruptibly(): Int {
        while (true) {
            try {
                return process.waitFor()
            } catch (_: InterruptedException) {
                // Keep waiting: the exit status is the only way this thread ends.
            }
        }
    }

    private fun joinUninterruptibly(thread: Thread, timeoutMs: Long) {
        val until = System.nanoTime() + TimeUnit.MILLISECONDS.toNanos(timeoutMs)
        while (thread.isAlive) {
            val left = TimeUnit.NANOSECONDS.toMillis(until - System.nanoTime())
            if (left <= 0) return
            try {
                thread.join(left)
            } catch (_: InterruptedException) {
                // Keep waiting within the bound.
            }
        }
    }

    private fun thread(name: String, body: () -> Unit): Thread =
        Thread(body, name).apply {
            isDaemon = true
            start()
        }

    private companion object {
        const val DRAIN_MS = 5_000L

        /** Far above any log line; a longer one is dropped whole. */
        const val MAX_LINE_BYTES = 1024 * 1024
    }
}
