package media.scryer.app.core

import java.net.Inet4Address
import java.net.InetAddress

/** Which of a device's addresses another device on the same network could use. */
object Addresses {
    /** Private IPv4 addresses, in the order given. Loopback, link-local and public ones are left out. */
    fun reachable(candidates: List<InetAddress>): List<Inet4Address> =
        candidates.filterIsInstance<Inet4Address>().filter { it.isSiteLocalAddress }

    fun origin(host: String, port: Int): String = "http://$host:$port"
}
