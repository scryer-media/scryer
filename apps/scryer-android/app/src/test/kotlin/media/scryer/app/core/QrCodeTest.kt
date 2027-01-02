package media.scryer.app.core

import java.io.File
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Test

class QrCodeTest {
    private fun rows(code: QrCode): List<String> =
        (0 until code.size).map { y -> (0 until code.size).joinToString("") { x -> if (code.dark(x, y)) "#" else "." } }

    @Test
    fun aShortAddressFitsTheSecondVersion() {
        val code = QrCode.encode("http://192.168.1.42:8080")
        assertNotNull(code)
        assertEquals(25, code!!.size)
    }

    @Test
    fun theThreeFindersAreWhereAReaderLooksForThem() {
        val rows = rows(QrCode.encode("http://192.168.1.42:8080")!!)
        assertEquals("#######", rows[0].take(7))
        assertEquals("#######", rows[0].takeLast(7))
        assertEquals("#######", rows[24].take(7))
        assertEquals("#.###.#", rows[3].take(7))
    }

    @Test
    fun textTooLongForTheTenthVersionIsRefused() {
        assertNotNull(QrCode.encode("x".repeat(213)))
        assertNull(QrCode.encode("x".repeat(214)))
    }

    /** The whole code for one address, as a QR reader decoded it when this was written. */
    @Test
    fun anAddressEncodesToTheCodeAReaderDecoded() {
        assertEquals(ADDRESS_CODE, rows(QrCode.encode("http://192.168.1.42:8080")!!))
    }

    /** Writes the codes a reader is checked against when SCRYER_QR_DUMP names a folder. */
    @Test
    fun dumpForAReader() {
        val folder = System.getenv("SCRYER_QR_DUMP") ?: return
        for ((name, text) in SAMPLES) File(folder, "$name.txt").writeText(rows(QrCode.encode(text)!!).joinToString("\n"))
    }

    private companion object {
        val ADDRESS_CODE = listOf(
            "#######.#..#.#..#.#######",
            "#.....#...##..#...#.....#",
            "#.###.#.#...###...#.###.#",
            "#.###.#...#..#.#..#.###.#",
            "#.###.#..#..##..#.#.###.#",
            "#.....#.#...##..#.#.....#",
            "#######.#.#.#.#.#.#######",
            ".........#...............",
            "#.#...##..##..##...#..#.#",
            ".#.#.#.#.###.###.##..#.##",
            "#...#.##.#....#####.###.#",
            ".###...#.####..##.#.##...",
            "##.#.#####....#.###.....#",
            ".#.......#...###..#....##",
            "##.####..###.####...###.#",
            "....##............#......",
            "#####.##.#.##.#.#####..#.",
            "........#.#.#.###...#.#.#",
            "#######.#...###.#.#.##..#",
            "#.....#..#.##...#...#....",
            "#.###.#..#..#.########.#.",
            "#.###.#..##..##.#..#####.",
            "#.###.#.#######.#..##..##",
            "#.....#..#.....##..##....",
            "#######.#.##..###.#..#..#",
        )

        val SAMPLES = mapOf(
            "v2" to "http://192.168.1.42:8080",
            "v4" to "http://scryer-living-room.local:8080/setup?from=tv",
            "v7" to "http://[fd12:3456:789a:1::1f3c]:8080/" + "a".repeat(80),
            "v10" to "x".repeat(213),
        )
    }
}
