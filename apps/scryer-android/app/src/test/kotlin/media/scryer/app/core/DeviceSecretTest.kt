package media.scryer.app.core

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class DeviceSecretTest {
    @Test
    fun aSecretIsSixtyFourHexDigitsOfTheBytesGiven() {
        val secret = DeviceSecret.generate { bytes -> for (i in bytes.indices) bytes[i] = (i * 9 - 7).toByte() }
        assertEquals(64, secret.length)
        assertTrue(secret.all { it in "0123456789abcdef" })
        assertTrue(secret.startsWith("f9020b14"))
    }

    @Test
    fun differentBytesGiveDifferentSecrets() {
        val one = DeviceSecret.generate { it.fill(1) }
        val two = DeviceSecret.generate { it.fill(2) }
        assertNotEquals(one, two)
    }

    @Test
    fun theCookieIsHiddenFromScriptsAndNamesTheSecret() {
        assertEquals(
            "scryer_device_session=abc; Path=/; HttpOnly; SameSite=Lax",
            DeviceSecret.cookie("abc"),
        )
    }
}
