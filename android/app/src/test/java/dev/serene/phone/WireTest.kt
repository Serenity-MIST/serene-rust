package dev.serene.phone

import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import java.io.ByteArrayInputStream
import java.io.File
import java.io.IOException

class WireTest {
    private fun fails(f: () -> Unit) = try { f(); false } catch (_: IOException) { true }

    @Test fun `heads come one after the other`() {
        val s = ByteArrayInputStream("PUT /a%20b+c?to=x%26y+z HTTP/1.1\r\nContent-length: 3\r\n\r\nabcGET / HTTP/1.1\r\n\r\n".toByteArray())
        val h = Head.read(s)!!
        assertEquals(listOf("PUT", "/a b+c", "x&y z", 3L), listOf(h.method, h.path, h.query("to"), h.length))
        assertArrayEquals("abc".toByteArray(), Head.all(s, 3, 9))
        assertEquals("GET", Head.read(s)!!.method)
        assertNull(Head.read(s))
        assertTrue(fails { Head.read(ByteArrayInputStream("GET / HT".toByteArray())) })
        assertEquals("ä b/ü%+.txt", Head.decode(Head.encode("ä b/ü%+.txt")))
    }

    @Test fun `ranges stay inside the file`() {
        assertEquals(0L to 10L, Head.range("bytes=0-", 10))
        assertEquals(4L to 6L, Head.range("bytes=4-99", 10))
        assertNull(Head.range("bytes=10-", 10)); assertNull(Head.range("bytes=0-", 0)); assertNull(Head.range("x", 5))
    }

    @Test fun `no path leads out of the storage`() {
        val d = File(System.getProperty("java.io.tmpdir"), "serene-tree-${System.nanoTime()}").apply { mkdirs() }
        val (main, card) = File(d, "main").apply { File(this, "DCIM").mkdirs() } to File(d, "card").apply { mkdirs() }
        File(d, "secret").writeText("x")
        val t = Tree(mapOf("" to main, "SD card" to card))
        assertEquals(File(main, "DCIM"), t.file("/DCIM/"))
        assertEquals(File(card, "a.txt"), t.file("/SD card/a.txt"))
        assertNull(t.file("/../secret")); assertNull(t.file("/DCIM/../../secret"))
        java.nio.file.Files.createSymbolicLink(File(main, "out").toPath(), d.toPath())
        assertNull(t.file("/out/secret"))
        assertEquals(setOf("DCIM", "out", "SD card"), t.list("/").map { it.first }.toSet())
        d.deleteRecursively()
    }

    @Test fun `a file comes in pieces and goes on where it broke off`() {
        val d = File(System.getProperty("java.io.tmpdir"), "serene-pieces-${System.nanoTime()}").apply { mkdirs() }
        val f = File(d, "a.txt")
        assertNull(takePiece(f, 0, 3, 6, false, ByteArrayInputStream("abc".toByteArray())))
        assertTrue(fails { takePiece(f, 5, 1, 6, false, ByteArrayInputStream("f".toByteArray())) })
        assertTrue(fails { takePiece(f, 3, 3, 6, false, ByteArrayInputStream("d".toByteArray())) })
        assertEquals(f, takePiece(f, 3, 3, 6, false, ByteArrayInputStream("def".toByteArray())))
        assertEquals("abcdef", f.readText())
        assertEquals(File(d, "a (2).txt"), takePiece(f, 0, 1, 1, true, ByteArrayInputStream("x".toByteArray())))
        assertEquals(f, takePiece(f, 0, 0, 0, false, ByteArrayInputStream(ByteArray(0))))
        d.deleteRecursively()
    }

    @Test fun `what Android says of its networks is understood`() {
        assertEquals("The Extender 5G", HomeWifi.here("Wifi is enabled\nWifi scanning is always available\n==== Primary ClientModeManager instance ====\nWifi is connected to \"The Extender 5G\"\nWifiInfo: SSID: x"))
        assertNull(HomeWifi.here("Wifi is enabled\nWifi is not connected"))
        assertEquals(listOf(0 to "home", 12 to "The Extender 5G"), HomeWifi.saved("Network Id      SSID                         Security type\n0            home                             wpa2-psk/wpa3-sae^\n12           The Extender 5G                  wpa2-psk\n"))
        val heard = "    BSSID              Frequency      RSSI           Age(sec)     SSID                                 Flags\n" +
            "  aa:bb:cc:dd:ee:01       5180    -61(0:-63/1:-65)    3.120    The Extender 5G                   [WPA2-PSK-CCMP][ESS]\n  aa:bb:cc:dd:ee:02       2412    -48    3.120    The Extender 5G                   [WPA2-PSK-CCMP][ESS]\n"
        assertEquals(-48, HomeWifi.strength(heard, "The Extender 5G"))
        assertNull(HomeWifi.strength(heard, "home"))
    }

    @Test fun `only the last connection writes to a file`() {
        val d = File(System.getProperty("java.io.tmpdir"), "serene-writers-${System.nanoTime()}").apply { mkdirs() }
        val f = File(d, "a.txt")
        // the first is in the middle of its piece when another begins the file anew
        val slow = object : java.io.InputStream() {
            var n = 0
            override fun read(): Int { if (n++ == 1) assertNull(takePiece(f, 0, 2, 4, false, ByteArrayInputStream("ab".toByteArray()))); return 'x'.code }
            override fun read(b: ByteArray, at: Int, len: Int): Int { b[at] = read().toByte(); return 1 }
        }
        assertTrue(fails { takePiece(f, 0, 4, 4, false, slow) })
        assertEquals(f, takePiece(f, 2, 2, 4, false, ByteArrayInputStream("cd".toByteArray())))
        assertEquals("abcd", f.readText())
        d.deleteRecursively()
    }

    @Test fun aNewerVersionIsKnown() {
        assertTrue(Update.newer("v0.1.10", "0.1.9") && Update.newer("v0.2.0", "0.1.10") && Update.newer("v0.1.4.1", "0.1.4"))
        assertTrue(!Update.newer("v0.1.4", "0.1.4") && !Update.newer("v0.1.3", "0.1.4") && !Update.newer("nonsense", "0.1.4"))
    }

    @Test fun onlyWhoKnowsTheWordHearsWhatIsCopied() {
        fun meet(app: String, helper: String): Pair<Boolean, Boolean> {
            val (toHelper, toApp) = java.io.PipedOutputStream() to java.io.PipedOutputStream()
            val (atHelper, atApp) = java.io.PipedInputStream(toHelper) to java.io.PipedInputStream(toApp)
            var served = false
            val t = kotlin.concurrent.thread { try { served = Helper.serve(helper, atHelper, toApp) } catch (_: java.io.IOException) {}; toApp.close() }
            val greeted = try { Helper.greet(app, atApp, toHelper) } catch (_: java.io.IOException) { false }
            t.join()
            return greeted to served
        }
        assertEquals(true to true, meet("word", "word"))
        assertEquals(false to false, meet("word", "another"))
        assertEquals("two\nlines ü", Wire.unquote(Wire.quote("two\nlines ü")))
    }
}
