package media.scryer.app.core

/**
 * The secret this app shares with the server it starts.
 *
 * Every app on the device can reach the server's address, so the address
 * proves nothing. A new secret is made at each start, handed to the server in
 * its environment, and set as a cookie in this app's own screen: a request
 * that carries it comes from that screen, and needs no sign-in.
 */
object DeviceSecret {
    /** The server reads the secret from this variable, then removes it. */
    const val ENVIRONMENT = "SCRYER_DEVICE_SESSION_SECRET"

    /** The cookie the server looks for. */
    const val COOKIE = "scryer_device_session"

    private const val BYTES = 32
    private const val HEX = "0123456789abcdef"

    /** A fresh secret: 256 random bits as 64 hex digits. */
    fun generate(fill: (ByteArray) -> Unit): String {
        val bytes = ByteArray(BYTES)
        fill(bytes)
        val text = StringBuilder(BYTES * 2)
        for (byte in bytes) {
            val value = byte.toInt() and 0xff
            text.append(HEX[value ushr 4]).append(HEX[value and 0x0f])
        }
        return text.toString()
    }

    /** The cookie line for the app's screen: sent to this server only, and hidden from pages' scripts. */
    fun cookie(secret: String): String = "$COOKIE=$secret; Path=/; HttpOnly; SameSite=Lax"
}
