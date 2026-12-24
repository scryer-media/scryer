package media.scryer.app.core

import kotlin.math.max
import kotlin.math.min
import kotlin.math.pow
import kotlin.math.roundToInt

/**
 * The colours the app's own screens are drawn in: solid, as 0xAARRGGBB.
 * They come from Scryer's page, so the look the person chose there is the
 * look of the whole app.
 */
data class Look(
    val ground: Int,
    val surface: Int,
    /** Headings, and the ring around what the remote is on. */
    val ink: Int,
    val muted: Int,
    val accent: Int,
    val onAccent: Int,
    /** Running text: the ink, a little quieter. */
    val text: Int = mix(ink, ground, 0.9f),
) {
    /** Whether dark things show up on the ground. */
    val isLight: Boolean get() = contrast(ground, BLACK) > contrast(ground, WHITE)

    /** The form [parse] reads. */
    fun encoded(): String = listOf(ground, surface, ink, muted, accent, onAccent).joinToString(" ") {
        "#" + (it and RGB).toString(16).padStart(6, '0')
    }

    companion object {
        private const val RGB = 0xFFFFFF
        private const val BLACK = 0xFF000000.toInt()
        private const val WHITE = 0xFFFFFFFF.toInt()

        /** Scryer's own colours, until a page has said otherwise. */
        val DEFAULT = Look(
            ground = 0xFF070D1C.toInt(),
            surface = 0xFF0C1428.toInt(),
            ink = 0xFFF4F6FF.toInt(),
            muted = 0xFF9AA6CB.toInt(),
            accent = 0xFF5B64FF.toInt(),
            onAccent = 0xFFF4F6FF.toInt(),
            text = 0xFFDBE5FF.toInt(),
        )

        private const val COLOURS = 6
        private const val COLOUR_LENGTH = 7
        private const val ENCODED_LENGTH = COLOURS * COLOUR_LENGTH + COLOURS - 1

        /** What large text and a focus ring need to be made out. */
        private const val LEAST_CONTRAST = 3.0

        /** What the page answered, as a script's result arrives: the text in quotes, or anything at all. */
        fun fromPage(answer: String?): Look? {
            if (answer == null || answer.length != ENCODED_LENGTH + 2) return null
            if (answer.first() != '"' || answer.last() != '"') return null
            return parse(answer.substring(1, answer.length - 1))
        }

        /**
         * Exactly six `#rrggbb` colours, one space apart, in the order they
         * are declared above; null for anything else, and for colours nobody
         * could read the screen in.
         */
        fun parse(text: String): Look? {
            if (text.length != ENCODED_LENGTH) return null
            val colours = text.split(' ').map { colour(it) ?: return null }
            if (colours.size != COLOURS) return null
            val look = Look(colours[0], colours[1], colours[2], colours[3], colours[4], colours[5])
            val readable = contrast(look.ink, look.ground) >= LEAST_CONTRAST && contrast(look.ink, look.surface) >= LEAST_CONTRAST
            return look.takeIf { readable }
        }

        private fun colour(text: String): Int? {
            if (text.length != COLOUR_LENGTH || text[0] != '#') return null
            val digits = text.substring(1)
            if (!digits.all { it in '0'..'9' || it in 'a'..'f' }) return null
            return digits.toInt(16) or BLACK
        }

        /** [share] of [over] on top of [under]. */
        fun mix(over: Int, under: Int, share: Float): Int {
            fun channel(shift: Int): Int {
                val top = (over shr shift) and 0xFF
                val bottom = (under shr shift) and 0xFF
                return (top * share + bottom * (1 - share)).roundToInt() shl shift
            }
            return BLACK or channel(16) or channel(8) or channel(0)
        }

        /** The WCAG contrast of two colours, from 1 to 21. */
        private fun contrast(one: Int, other: Int): Double {
            val a = luminance(one)
            val b = luminance(other)
            return (max(a, b) + 0.05) / (min(a, b) + 0.05)
        }

        private fun luminance(colour: Int): Double {
            fun channel(shift: Int): Double {
                val value = ((colour shr shift) and 0xFF) / 255.0
                return if (value <= 0.04045) value / 12.92 else ((value + 0.055) / 1.055).pow(2.4)
            }
            return 0.2126 * channel(16) + 0.7152 * channel(8) + 0.0722 * channel(0)
        }
    }
}
