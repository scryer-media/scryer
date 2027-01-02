package media.scryer.app.core

import java.net.InetAddress
import org.junit.Assert.assertEquals
import org.junit.Test

class AddressesTest {
    private fun address(text: String) = InetAddress.getByName(text)

    @Test
    fun onlyPrivateIpv4AddressesAreOffered() {
        val candidates = listOf("127.0.0.1", "169.254.3.4", "fe80::1", "8.8.8.8", "192.168.1.42", "10.0.0.7").map(::address)
        assertEquals(listOf("192.168.1.42", "10.0.0.7"), Addresses.reachable(candidates).map { it.hostAddress })
    }

    @Test
    fun originNamesHostAndPort() {
        assertEquals("http://192.168.1.42:8080", Addresses.origin("192.168.1.42", 8080))
    }
}
