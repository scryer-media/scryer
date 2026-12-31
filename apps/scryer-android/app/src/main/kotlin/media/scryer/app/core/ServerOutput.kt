package media.scryer.app.core

/**
 * What the server this app started tells it on its standard output.
 *
 * Any app on the device can answer on the server's address, so an answer
 * there proves nothing. Only the app's own child process can write to the
 * output the app reads, so this line does.
 */
object ServerOutput {
    /** The whole line the server writes once its address is its own. */
    const val BOUND = "SCRYER_DEVICE_SERVER_BOUND"

    /** Whether [line] says the server holds its address. */
    fun isBound(line: String): Boolean = line == BOUND
}
