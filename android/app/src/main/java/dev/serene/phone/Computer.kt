package dev.serene.phone

import android.content.Context
import android.net.Uri
import android.os.Build
import org.json.JSONArray
import org.json.JSONObject
import java.io.BufferedInputStream
import java.io.BufferedOutputStream
import java.io.Closeable
import java.io.File
import java.io.IOException
import java.io.InputStream
import java.io.OutputStream
import java.io.RandomAccessFile
import java.net.DatagramPacket
import java.net.DatagramSocket
import java.net.InetAddress
import java.net.InetSocketAddress
import java.net.NetworkInterface
import java.net.Socket
import javax.net.ssl.SSLSocket

class Refused(val status: Int) : IOException("the computer said $status")

/** The paired computer: its certificate's print, its name, and where it was last. */
data class Paired(val print: String, val name: String, val host: String, val port: Int)

/** One connection to the computer. */
class Connection(val socket: SSLSocket) : Closeable {
    val input: InputStream = BufferedInputStream(socket.inputStream, 64 shl 10)
    val output: OutputStream = BufferedOutputStream(socket.outputStream, 64 shl 10)

    fun ask(first: String, length: Long = 0, vararg more: Pair<String, String>, body: (OutputStream) -> Unit = {}): Head {
        Head("$first HTTP/1.1", more.toMutableList()).also { it["Content-Length"] = length }.write(output)
        body(output)
        output.flush()
        return Head.read(input) ?: throw IOException("the computer hung up")
    }

    fun call(first: String, body: JSONObject? = null): String {
        val b = body?.toString()?.toByteArray() ?: ByteArray(0)
        val h = ask(first, b.size.toLong()) { it.write(b) }
        val a = Head.all(input, h.length ?: 0, 16 shl 20)
        if (h.status >= 300) throw Refused(h.status)
        return String(a)
    }

    override fun close() { try { socket.close() } catch (_: IOException) {} }
}

/** What this app asks of the computer. Everything here waits for the network: never on the main thread. */
object Computer {
    const val PORT = 47810
    private const val FIND = 47811

    fun paired(c: Context) = App.prefs(c).run {
        getString("print", null)?.let { Paired(it, getString("name", null) ?: "PC", getString("host", null) ?: "", getInt("port", PORT)) }
    }

    fun remember(c: Context, p: Paired?) = App.prefs(c).edit().apply {
        if (p == null) { remove("print"); remove("name"); remove("host"); remove("port") } else { putString("print", p.print); putString("name", p.name); putString("host", p.host); putInt("port", p.port) }
    }.apply()

    private fun open(host: String, port: Int, print: String, wait: Int = 4000): Connection {
        val tcp = Socket()
        try {
            // through the Wi-Fi, also while Android prefers the mobile network because the Wi-Fi has no internet
            try { App.home?.bindSocket(tcp) } catch (_: IOException) {}
            tcp.tcpNoDelay = true
            tcp.connect(InetSocketAddress(host, port), wait)
            tcp.soTimeout = 15000
            return Connection(Keys.secure(tcp, print, true)).also { it.socket.soTimeout = 60000 }
        } catch (e: Exception) { tcp.close(); throw e as? IOException ?: IOException(e) }
    }

    /** Where it was last, else it is looked for in the network. */
    fun connect(c: Context): Connection {
        val p = paired(c) ?: throw IOException("not paired")
        try { if (p.host.isNotEmpty()) return open(p.host, p.port, p.print) } catch (e: IOException) { App.log("connect ${p.host}: $e") }
        val (host, port) = find(p.print) ?: throw IOException("the computer is not in this network")
        return open(host, port, p.print).also { remember(c, p.copy(host = host, port = port)) }
    }

    /** "SERENE1 <print>" to everybody at home; only the computer that is meant answers. */
    private fun find(print: String): Pair<String, Int>? = try {
        DatagramSocket().use { s ->
            try { App.home?.bindSocket(s) } catch (_: IOException) {}
            s.broadcast = true
            s.soTimeout = 500
            val ask = "SERENE1 ${print.take(32)}"
            val to = NetworkInterface.getNetworkInterfaces().asSequence().filter { it.isUp && !it.isLoopback }.flatMap { it.interfaceAddresses }.mapNotNull { it.broadcast }.toList() + InetAddress.getByName("255.255.255.255")
            repeat(3) {
                for (a in to) try { s.send(DatagramPacket(ask.toByteArray(), ask.length, a, FIND)) } catch (_: IOException) {}
                try {
                    val b = DatagramPacket(ByteArray(256), 256)
                    while (true) {
                        s.receive(b)
                        val said = String(b.data, 0, b.length)
                        if (said.startsWith("$ask ")) return@use b.address.hostAddress!! to (said.substringAfterLast(' ').toIntOrNull() ?: PORT)
                    }
                } catch (_: java.net.SocketTimeoutException) {}
            }
            null
        }
    } catch (e: IOException) { null }

    /** The address from the code on the computer's screen: `serene://pair?h=..&p=..&f=..&s=..&n=..`. */
    fun pair(c: Context, code: String): Paired {
        val u = Uri.parse(code)
        if (u.scheme != "serene" || u.host != "pair") throw IOException("This is not the code of a Serene computer.")
        fun q(n: String) = u.getQueryParameter(n) ?: throw IOException("This code is not whole.")
        val p = Paired(q("f"), q("n"), q("h"), q("p").toInt())
        // a phone that joins the Wi-Fi this moment needs a while
        val until = System.currentTimeMillis() + 20_000
        var pc: Connection? = null
        while (pc == null) try { pc = open(p.host, p.port, p.print) } catch (e: IOException) { if (System.currentTimeMillis() > until) throw e; Thread.sleep(2000) }
        pc.use {
            it.call("POST /pair", JSONObject().put("secret", q("s")).put("name", phoneName(c)))
        }
        remember(c, p)
        return p
    }

    fun phoneName(c: Context): String = android.provider.Settings.Global.getString(c.contentResolver, "device_name") ?: Build.MODEL

    /** For one question. */
    fun call(c: Context, first: String, body: JSONObject? = null): String = connect(c).use { it.call(first, body) }

    data class Item(val name: String, val path: String, val folder: Boolean, val size: Long = 0, val at: Long = 0)

    fun places(c: Context) = JSONArray(call(c, "GET /places")).let { a -> List(a.length()) { a.getJSONObject(it) } }.map { Item(it.getString("n"), it.getString("p"), true) }

    fun list(c: Context, path: String): List<Item> {
        val slash = if ('\\' in path) "\\" else "/"
        val a = JSONArray(call(c, "GET /list?path=${Head.encode(path)}"))
        return List(a.length()) { a.getJSONObject(it) }.map { Item(it.getString("n"), path.trimEnd('\\', '/') + slash + it.getString("n"), it.optBoolean("d"), it.optLong("s"), it.optLong("m")) }
    }

    fun search(c: Context, words: String) = JSONArray(call(c, "GET /search?q=${Head.encode(words)}")).let { a -> List(a.length()) { a.getJSONObject(it) } }.map { Item(it.getString("n"), it.getString("p"), it.optBoolean("d"), it.optLong("s")) }

    /** Tries `f` again while the network comes and goes, for a minute and a half without any progress. */
    private fun <T> patiently(progress: () -> Long, f: () -> T): T {
        var (last, since) = progress() to System.currentTimeMillis()
        while (true) try { return f() } catch (e: IOException) {
            if (e is Refused || Thread.interrupted()) throw e
            if (progress() != last) { last = progress(); since = System.currentTimeMillis() }
            if (System.currentTimeMillis() - since > 90_000) throw e
            Thread.sleep(700)
        }
    }

    /** Copies a file from the computer into `folder`; a copy that broke off goes on where it was. */
    fun fetch(c: Context, item: Item, folder: File, each: (Long, Long) -> Unit): File {
        folder.mkdirs()
        val part = File(folder, item.name + PART)
        patiently({ part.length() }) {
            connect(c).use { pc ->
                val from = part.length()
                val h = if (from > 0) pc.ask("GET /file?path=${Head.encode(item.path)}", 0, "Range" to "bytes=$from-") else pc.ask("GET /file?path=${Head.encode(item.path)}")
                if (h.status == 416 && from == item.size) return@use // it was whole already
                if (h.status == 416) { part.delete(); throw IOException("another file than before") }
                if (h.status >= 300) throw Refused(h.status)
                val whole = from + (h.length ?: 0)
                java.io.FileOutputStream(part, from > 0).use { out -> Head.copy(pc.input, out, h.length ?: 0) { each(from + it, whole) } }
            }
        }
        val to = free(File(folder, item.name))
        if (!part.renameTo(to)) throw IOException("cannot name the file")
        return to
    }

    /** Copies something of this phone to the computer: `to` is `inbox`, `photos` or a folder's path. False: a photo that is there already. */
    fun send(c: Context, name: String, size: Long, to: String, open: () -> InputStream, each: (Long, Long) -> Unit = { _, _ -> }): Boolean {
        val where = if (to == "inbox" || to == "photos") "to=$to&name=${Head.encode(name)}" else "path=${Head.encode(to.trimEnd('\\', '/') + (if ('\\' in to) "\\" else "/") + name)}"
        var there = 0L
        return patiently({ there }) {
            connect(c).use { pc ->
                val have = JSONObject(pc.call("GET /have?$where&total=$size"))
                if (have.optBoolean("whole")) return@use false
                there = have.optLong("have").takeIf { it <= size } ?: 0
                open().use { from ->
                    var skip = there
                    while (skip > 0) { val n = from.skip(skip); if (n <= 0) throw IOException("the file got shorter"); skip -= n }
                    do {
                        val n = minOf(PIECE, size - there)
                        val h = pc.ask("PUT /file?$where&offset=$there&total=$size", n) { out -> Head.copy(from, out, n) { each(there + it, size) } }
                        Head.all(pc.input, h.length ?: 0, 1 shl 20)
                        if (h.status >= 300) throw Refused(h.status)
                        there += n
                    } while (there < size)
                }
                true
            }
        }
    }

    const val PART = ".serene-part"
    private const val PIECE = 8L shl 20

    /** `a.txt`, or `a (2).txt` when there is one already. */
    fun free(f: File): File = generateSequence(1) { it + 1 }.map { if (it == 1) f else File(f.parentFile, "${f.nameWithoutExtension} ($it)" + (if (f.extension.isEmpty()) "" else ".${f.extension}")) }.first { !it.exists() }

    /** A connection for the touchpad: each line is a move. */
    fun input(c: Context): Connection = connect(c).also { if (it.ask("GET /input").status != 200) throw IOException("no touchpad") }
}

/** Writes one piece of a file with `total` bytes at `offset`. With the last one it gets its name; the file, or null while more is to come. */
fun takePiece(to: File, offset: Long, length: Long, total: Long, free: Boolean, from: InputStream): File? {
    if (offset < 0 || length < 0 || offset + length > total) throw IOException("a piece outside the file")
    val part = File(to.parentFile, to.name + Computer.PART)
    // a broken connection may still have some of the file to write when a new one goes on with it: only the last one writes
    val me = Any()
    writers[part.path] = me
    fun mine() { if (writers[part.path] !== me) throw IOException("another connection goes on with it") }
    RandomAccessFile(part, "rw").use { f ->
        synchronized(writers) { mine(); if (f.length() < offset) { if (f.length() == 0L) part.delete(); throw IOException("a hole") }; f.setLength(offset) }
        f.seek(offset)
        Head.copy(from, object : OutputStream() {
            override fun write(b: Int) = write(byteArrayOf(b.toByte()), 0, 1)
            override fun write(b: ByteArray, at: Int, n: Int) = synchronized(writers) { mine(); f.write(b, at, n) }
        }, length)
        // now and then, so that the end does not wait for a whole film to get to the storage
        if (offset + length == total || offset / SYNC != (offset + length) / SYNC) f.fd.sync()
    }
    if (offset + length < total) return null
    val name = if (free) Computer.free(to) else to
    synchronized(writers) { mine(); if (!part.renameTo(name)) throw IOException("cannot name the file"); writers.remove(part.path) }
    return name
}

private val writers = java.util.concurrent.ConcurrentHashMap<String, Any>()
private const val SYNC = 64L shl 20
