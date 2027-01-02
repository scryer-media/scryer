package media.scryer.app.server

import java.io.IOException
import java.net.HttpURLConnection
import java.net.InetSocketAddress
import java.net.NetworkInterface
import java.net.Socket
import java.net.SocketException
import java.net.URL
import media.scryer.app.core.Addresses

/** Asks the running server whether it answers, and on which addresses. Never call on the main thread. */
object Probe {
    private const val TIMEOUT_MS = 2_000

    /** Whether the server's health route answers on loopback. */
    fun healthy(port: Int): Boolean {
        val connection = try {
            URL(Addresses.origin(ScryerService.HOST, port) + "/health").openConnection() as HttpURLConnection
        } catch (_: IOException) {
            return false
        }
        return try {
            connection.connectTimeout = TIMEOUT_MS
            connection.readTimeout = TIMEOUT_MS
            connection.instanceFollowRedirects = false
            connection.responseCode == HttpURLConnection.HTTP_OK
        } catch (_: IOException) {
            false
        } finally {
            connection.disconnect()
        }
    }

    /**
     * The address another device on the network can use, or null while the
     * server listens on this device only. A connection to the device's own
     * network address succeeds only when the server accepts them there.
     */
    fun networkOrigin(port: Int): String? {
        val addresses = try {
            NetworkInterface.getNetworkInterfaces()?.toList().orEmpty()
                .filter { it.isUp && !it.isLoopback }
                .flatMap { it.inetAddresses.toList() }
        } catch (_: SocketException) {
            emptyList()
        }
        for (address in Addresses.reachable(addresses)) {
            val accepted = try {
                Socket().use { socket ->
                    socket.connect(InetSocketAddress(address, port), TIMEOUT_MS)
                    true
                }
            } catch (_: IOException) {
                false
            }
            val host = address.hostAddress
            if (accepted && host != null) return Addresses.origin(host, port)
        }
        return null
    }
}
