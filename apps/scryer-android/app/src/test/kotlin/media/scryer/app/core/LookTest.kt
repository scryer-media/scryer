package media.scryer.app.core

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class LookTest {
    private val ocean = "#061b26 #0b2937 #e1f5fa #9fb4ba #087e98 #ffffff"
    private val slate = "#edf0f4 #ffffff #202b3a #4d5663 #315f9c #ffffff"

    @Test
    fun aPagesAnswerIsReadInOrder() {
        val look = Look.fromPage("\"$ocean\"")!!
        assertEquals(0xFF061B26.toInt(), look.ground)
        assertEquals(0xFF0B2937.toInt(), look.surface)
        assertEquals(0xFFE1F5FA.toInt(), look.ink)
        assertEquals(0xFF9FB4BA.toInt(), look.muted)
        assertEquals(0xFF087E98.toInt(), look.accent)
        assertEquals(0xFFFFFFFF.toInt(), look.onAccent)
    }

    @Test
    fun aLookIsKeptInTheFormItIsReadIn() {
        val look = Look.parse(ocean)!!
        assertEquals(ocean, look.encoded())
        assertEquals(look, Look.parse(look.encoded()))
    }

    @Test
    fun anythingElseIsNoLook() {
        assertNull(Look.fromPage(null))
        assertNull(Look.fromPage("null"))
        assertNull(Look.fromPage("\"\""))
        assertNull(Look.fromPage(ocean))
        assertNull(Look.fromPage("\"$ocean $ocean\""))
        assertNull(Look.parse(ocean.uppercase()))
        assertNull(Look.parse(ocean.replace(' ', ',')))
        assertNull(Look.parse(ocean.replace("#061b26", "#061b2g")))
        assertNull(Look.parse(ocean.replace("#061b26", "#-61b26")))
        // The right length with the wrong number of colours.
        assertNull(Look.parse(ocean.replace("#061b26 #0b2937", "#061b26000b2937")))
    }

    @Test
    fun coloursNobodyCanReadAreRefused() {
        assertNull(Look.parse(ocean.replace("#e1f5fa", "#061b26")))
        assertNull(Look.parse(ocean.replace("#0b2937", "#e1f5fa")))
    }

    @Test
    fun aLightGroundIsKnown() {
        assertTrue(Look.parse(slate)!!.isLight)
        assertFalse(Look.parse(ocean)!!.isLight)
        assertFalse(Look.DEFAULT.isLight)
    }

    @Test
    fun mixingIsByChannel() {
        assertEquals(0xFF804020.toInt(), Look.mix(0xFFFF8040.toInt(), 0xFF000000.toInt(), 0.5f))
        assertEquals(0xFF112233.toInt(), Look.mix(0xFFFFFFFF.toInt(), 0xFF112233.toInt(), 0f))
    }
}
