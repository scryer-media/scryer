package media.scryer.app.core

import kotlin.math.abs
import kotlin.math.max

/**
 * A QR code for a short piece of text, such as the address of this device.
 *
 * Byte mode at error correction level M, versions 1 to 10: up to 213 bytes of
 * UTF-8. [encode] answers null for anything longer.
 */
class QrCode private constructor(val size: Int, private val modules: BooleanArray) {
    /** Whether the module in column [x] of row [y] is dark. */
    fun dark(x: Int, y: Int): Boolean = modules[y * size + x]

    companion object {
        private const val MAX_VERSION = 10

        /** Error correction codewords in each block at level M, by version. */
        private val ECC_PER_BLOCK = intArrayOf(0, 10, 16, 26, 18, 24, 16, 18, 22, 22, 26)

        /** Blocks at level M, by version. */
        private val BLOCKS = intArrayOf(0, 1, 1, 1, 2, 2, 4, 4, 4, 5, 5)

        fun encode(text: String): QrCode? {
            val bytes = text.toByteArray(Charsets.UTF_8)
            for (version in 1..MAX_VERSION) {
                val capacityBits = dataCodewords(version) * 8
                val countBits = if (version < 10) 8 else 16
                if (4 + countBits + bytes.size * 8 > capacityBits) continue
                return Builder(version).build(payload(bytes, countBits, capacityBits))
            }
            return null
        }

        /** The mode, the length, the bytes, then the standard's terminator and padding. */
        private fun payload(bytes: ByteArray, countBits: Int, capacityBits: Int): ByteArray {
            val bits = ArrayList<Boolean>(capacityBits)
            fun append(value: Int, length: Int) {
                for (i in length - 1 downTo 0) bits += (value ushr i) and 1 == 1
            }
            append(0b0100, 4)
            append(bytes.size, countBits)
            for (b in bytes) append(b.toInt() and 0xFF, 8)
            append(0, minOf(4, capacityBits - bits.size))
            append(0, (8 - bits.size % 8) % 8)
            var pad = 0xEC
            while (bits.size < capacityBits) {
                append(pad, 8)
                pad = pad xor (0xEC xor 0x11)
            }
            val out = ByteArray(bits.size / 8)
            for ((i, bit) in bits.withIndex()) if (bit) out[i ushr 3] = (out[i ushr 3].toInt() or (1 shl (7 - (i and 7)))).toByte()
            return out
        }

        private fun rawModules(version: Int): Int {
            var result = (16 * version + 128) * version + 64
            if (version >= 2) {
                val align = version / 7 + 2
                result -= (25 * align - 10) * align - 55
                if (version >= 7) result -= 36
            }
            return result
        }

        private fun dataCodewords(version: Int): Int = rawModules(version) / 8 - ECC_PER_BLOCK[version] * BLOCKS[version]

        /** Multiplies two elements of the field the standard's Reed-Solomon code works in. */
        private fun multiply(x: Int, y: Int): Int {
            var z = 0
            for (i in 7 downTo 0) {
                z = (z shl 1) xor ((z ushr 7) * 0x11D)
                z = z xor (((y ushr i) and 1) * x)
            }
            return z
        }

        private fun divisor(degree: Int): IntArray {
            val result = IntArray(degree)
            result[degree - 1] = 1
            var root = 1
            repeat(degree) {
                for (j in result.indices) {
                    result[j] = multiply(result[j], root)
                    if (j + 1 < result.size) result[j] = result[j] xor result[j + 1]
                }
                root = multiply(root, 0x02)
            }
            return result
        }

        private fun remainder(data: IntArray, divisor: IntArray): IntArray {
            val result = IntArray(divisor.size)
            for (b in data) {
                val factor = b xor result[0]
                System.arraycopy(result, 1, result, 0, result.size - 1)
                result[result.size - 1] = 0
                for (i in result.indices) result[i] = result[i] xor multiply(divisor[i], factor)
            }
            return result
        }
    }

    private class Builder(private val version: Int) {
        private val size = version * 4 + 17
        private val modules = BooleanArray(size * size)
        private val function = BooleanArray(size * size)

        fun build(data: ByteArray): QrCode {
            drawFunctionPatterns()
            drawCodewords(withErrorCorrection(data))
            var best = 0
            var lowest = Int.MAX_VALUE
            for (mask in 0..7) {
                applyMask(mask)
                drawFormat(mask)
                val penalty = penalty()
                if (penalty < lowest) {
                    lowest = penalty
                    best = mask
                }
                // Masking twice undoes it.
                applyMask(mask)
            }
            applyMask(best)
            drawFormat(best)
            return QrCode(size, modules)
        }

        private fun set(x: Int, y: Int, dark: Boolean) {
            modules[y * size + x] = dark
            function[y * size + x] = true
        }

        private fun drawFunctionPatterns() {
            for (i in 0 until size) {
                set(6, i, i % 2 == 0)
                set(i, 6, i % 2 == 0)
            }
            drawFinder(3, 3)
            drawFinder(size - 4, 3)
            drawFinder(3, size - 4)
            val positions = alignmentPositions()
            val last = positions.size - 1
            for (i in positions.indices) {
                for (j in positions.indices) {
                    val corner = (i == 0 && j == 0) || (i == 0 && j == last) || (i == last && j == 0)
                    if (!corner) drawAlignment(positions[i], positions[j])
                }
            }
            drawFormat(0)
            drawVersion()
        }

        private fun drawFinder(cx: Int, cy: Int) {
            for (dy in -4..4) {
                for (dx in -4..4) {
                    val x = cx + dx
                    val y = cy + dy
                    if (x !in 0 until size || y !in 0 until size) continue
                    val distance = max(abs(dx), abs(dy))
                    set(x, y, distance != 2 && distance != 4)
                }
            }
        }

        private fun drawAlignment(cx: Int, cy: Int) {
            for (dy in -2..2) for (dx in -2..2) set(cx + dx, cy + dy, max(abs(dx), abs(dy)) != 1)
        }

        private fun alignmentPositions(): IntArray {
            if (version == 1) return IntArray(0)
            val count = version / 7 + 2
            val step = (version * 4 + count * 2 + 1) / (count * 2 - 2) * 2
            val result = IntArray(count)
            result[0] = 6
            var position = size - 7
            for (i in count - 1 downTo 1) {
                result[i] = position
                position -= step
            }
            return result
        }

        private fun drawFormat(mask: Int) {
            // Level M is 0 in the two bits above the mask.
            val data = mask
            var rem = data
            repeat(10) { rem = (rem shl 1) xor ((rem ushr 9) * 0x537) }
            val bits = ((data shl 10) or rem) xor 0x5412
            fun bit(i: Int) = (bits ushr i) and 1 == 1

            for (i in 0..5) set(8, i, bit(i))
            set(8, 7, bit(6))
            set(8, 8, bit(7))
            set(7, 8, bit(8))
            for (i in 9 until 15) set(14 - i, 8, bit(i))

            for (i in 0 until 8) set(size - 1 - i, 8, bit(i))
            for (i in 8 until 15) set(8, size - 15 + i, bit(i))
            set(8, size - 8, true)
        }

        private fun drawVersion() {
            if (version < 7) return
            var rem = version
            repeat(12) { rem = (rem shl 1) xor ((rem ushr 11) * 0x1F25) }
            val bits = (version shl 12) or rem
            for (i in 0 until 18) {
                val dark = (bits ushr i) and 1 == 1
                val a = size - 11 + i % 3
                val b = i / 3
                set(a, b, dark)
                set(b, a, dark)
            }
        }

        /** Splits the data into the version's blocks, adds each block's correction codewords, and interleaves them. */
        private fun withErrorCorrection(data: ByteArray): IntArray {
            val blocks = BLOCKS[version]
            val eccLength = ECC_PER_BLOCK[version]
            val raw = rawModules(version) / 8
            val shortBlocks = blocks - raw % blocks
            val shortLength = raw / blocks
            val divisor = divisor(eccLength)
            val parts = ArrayList<IntArray>(blocks)
            var k = 0
            for (i in 0 until blocks) {
                val length = shortLength - eccLength + if (i < shortBlocks) 0 else 1
                val chunk = IntArray(length) { data[k + it].toInt() and 0xFF }
                k += length
                val ecc = remainder(chunk, divisor)
                val block = IntArray(shortLength + 1)
                System.arraycopy(chunk, 0, block, 0, length)
                System.arraycopy(ecc, 0, block, shortLength + 1 - eccLength, eccLength)
                parts += block
            }
            val result = IntArray(raw)
            var n = 0
            for (i in 0..shortLength) {
                for ((j, block) in parts.withIndex()) {
                    // A short block has no codeword in the last data column.
                    if (i != shortLength - eccLength || j >= shortBlocks) result[n++] = block[i]
                }
            }
            return result
        }

        private fun drawCodewords(data: IntArray) {
            var i = 0
            var right = size - 1
            while (right >= 1) {
                if (right == 6) right = 5
                for (vertical in 0 until size) {
                    for (j in 0..1) {
                        val x = right - j
                        val upward = (right + 1) and 2 == 0
                        val y = if (upward) size - 1 - vertical else vertical
                        if (!function[y * size + x] && i < data.size * 8) {
                            modules[y * size + x] = (data[i ushr 3] ushr (7 - (i and 7))) and 1 == 1
                            i++
                        }
                    }
                }
                right -= 2
            }
        }

        private fun applyMask(mask: Int) {
            for (y in 0 until size) {
                for (x in 0 until size) {
                    if (function[y * size + x]) continue
                    val invert = when (mask) {
                        0 -> (x + y) % 2 == 0
                        1 -> y % 2 == 0
                        2 -> x % 3 == 0
                        3 -> (x + y) % 3 == 0
                        4 -> (x / 3 + y / 2) % 2 == 0
                        5 -> x * y % 2 + x * y % 3 == 0
                        6 -> (x * y % 2 + x * y % 3) % 2 == 0
                        else -> ((x + y) % 2 + x * y % 3) % 2 == 0
                    }
                    if (invert) modules[y * size + x] = !modules[y * size + x]
                }
            }
        }

        /** The standard's four penalty rules; the mask with the lowest total reads best. */
        private fun penalty(): Int {
            var result = 0
            fun at(x: Int, y: Int, byRow: Boolean) = if (byRow) modules[y * size + x] else modules[x * size + y]
            for (byRow in listOf(true, false)) {
                for (line in 0 until size) {
                    var run = 1
                    for (i in 1 until size) {
                        if (at(i, line, byRow) == at(i - 1, line, byRow)) {
                            run++
                            if (run == 5) result += 3 else if (run > 5) result++
                        } else {
                            run = 1
                        }
                    }
                    for (i in 0..size - 11) {
                        if (finderLike(i, line, byRow)) result += 40
                    }
                }
            }
            for (y in 0 until size - 1) {
                for (x in 0 until size - 1) {
                    val color = modules[y * size + x]
                    if (color == modules[y * size + x + 1] && color == modules[(y + 1) * size + x] && color == modules[(y + 1) * size + x + 1]) result += 3
                }
            }
            val dark = modules.count { it }
            val total = size * size
            val k = (abs(dark * 20 - total * 10) + total - 1) / total - 1
            return result + max(k, 0) * 10
        }

        /** A finder's 1:1:3:1:1 run with four light modules before or after it, starting at [start] on a line. */
        private fun finderLike(start: Int, line: Int, byRow: Boolean): Boolean {
            fun dark(i: Int) = if (byRow) modules[line * size + start + i] else modules[(start + i) * size + line]
            return FINDER_AFTER.indices.all { dark(it) == FINDER_AFTER[it] } || FINDER_BEFORE.indices.all { dark(it) == FINDER_BEFORE[it] }
        }

        private companion object {
            val FINDER_AFTER = booleanArrayOf(true, false, true, true, true, false, true, false, false, false, false)
            val FINDER_BEFORE = booleanArrayOf(false, false, false, false, true, false, true, true, true, false, true)
        }
    }
}
