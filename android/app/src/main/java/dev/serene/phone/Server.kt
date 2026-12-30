package dev.serene.phone

import android.content.Context
import android.media.MediaScannerConnection
import android.os.Environment
import org.json.JSONArray
import org.json.JSONObject
import java.io.BufferedInputStream
import java.io.BufferedOutputStream
import java.io.File
import java.io.FileInputStream
import java.io.IOException
import java.io.InputStream
import java.io.OutputStream
import java.net.InetSocketAddress
import java.net.ServerSocket
import java.net.Socket
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale
import java.util.TimeZone
import java.util.concurrent.Executors
import java.util.concurrent.atomic.AtomicInteger

/** The folders of this phone as WebDAV shows them: the storage itself, and each card as a folder in it. No path leads out of them. */
class Tree(private val roots: Map<String, File>) {
    /** Null: not a place in here. */
    fun file(path: String): File? {
        val parts = path.split('/').filter { it.isNotEmpty() }
        if (parts.any { it == "." || it == ".." || '\u0000' in it }) return null
        val card = parts.firstOrNull()?.let { roots[it] }
        val root = card ?: roots[""] ?: return null
        val f = (if (card != null) parts.drop(1) else parts).fold(root) { d, n -> File(d, n) }
        // a link in there may point anywhere
        val real = f.canonicalPath
        return f.takeIf { roots.values.any { r -> real == r.canonicalPath || real.startsWith(r.canonicalPath + File.separator) } }
    }

    /** How a file is called for the computer; null: it is in none of the folders. */
    fun path(real: String): String? = roots.entries.filter { real.startsWith(it.value.path + "/") }.maxByOrNull { it.value.path.length }?.let { (if (it.key.isEmpty()) "" else "/${it.key}") + real.substring(it.value.path.length) }

    fun isRoot(f: File) = roots.values.any { it == f }

    fun list(path: String): List<Pair<String, File>> {
        val here = file(path)?.listFiles()?.map { it.name to it } ?: emptyList()
        return if (path.trim('/').isEmpty()) here + roots.filterKeys { it.isNotEmpty() }.toList() else here
    }

    companion object {
        fun of(c: Context): Tree {
            val main = Environment.getExternalStorageDirectory()
            // .../<card>/Android/data/<this app>/files: four up is the card
            val cards = c.getExternalFilesDirs(null).filterNotNull().mapNotNull { it.parentFile?.parentFile?.parentFile?.parentFile }.filter { it != main }
            return Tree(mapOf("" to main) + cards.mapIndexed { i, f -> (if (i == 0) "SD card" else "SD card ${i + 1}") to f })
        }
    }
}

/** This phone's files for the paired computer: WebDAV (Serene Files on the computer speaks it) over a connection only that computer gets. */
class Server(private val c: Context, private val tree: Tree, private val print: () -> String?, private val asked: (Boolean) -> Unit = {}, port: Int = PORT) {
    private val socket = ServerSocket().apply { reuseAddress = true; bind(InetSocketAddress(port)) }
    private val pool = Executors.newCachedThreadPool()
    private val open = AtomicInteger()

    fun start() {
        pool.execute {
            while (!socket.isClosed) {
                val tcp = try { socket.accept() } catch (_: IOException) { continue }
                if (open.incrementAndGet() > 24) { open.decrementAndGet(); tcp.close(); continue }
                pool.execute { try { talk(tcp) } catch (e: Exception) { if (e !is IOException) App.log("server: $e") } finally { open.decrementAndGet(); try { tcp.close() } catch (_: IOException) {} } }
            }
        }
    }

    fun stop() { try { socket.close() } catch (_: IOException) {}; pool.shutdownNow() }

    private fun talk(tcp: Socket) {
        val who = print() ?: return
        tcp.soTimeout = 10_000
        tcp.tcpNoDelay = true
        Keys.secure(tcp, who, false).use { s ->
            s.soTimeout = 120_000
            val input = BufferedInputStream(s.inputStream, 64 shl 10)
            val output = BufferedOutputStream(s.outputStream, 64 shl 10)
            while (true) {
                val h = Head.read(input) ?: return
                if (print() != who) return
                asked(h["X-Serene-Knock"] != null)
                answer(h, input, output)
                output.flush()
            }
        }
    }

    private fun reply(to: OutputStream, status: Int, body: ByteArray = ByteArray(0), kind: String? = null) {
        val h = Head("HTTP/1.1 $status ${words[status] ?: "Error"}")
        if (kind != null) h["Content-Type"] = kind
        h["Content-Length"] = body.size
        h.write(to)
        to.write(body)
    }

    /** A body nobody wanted has to be read, or it would be taken for the next question. */
    private fun skip(h: Head, from: InputStream) { Head.copy(from, object : OutputStream() { override fun write(b: Int) {}; override fun write(b: ByteArray, o: Int, n: Int) {} }, h.length ?: 0) }

    private fun answer(h: Head, input: InputStream, output: OutputStream) {
        if (h.method == "PUT") return put(h, input, output)
        skip(h, input)
        if (h.path == "/_serene/search") return reply(output, 200, search(h.query("q") ?: "").toString().toByteArray(), "application/json")
        if (h.path == "/_serene/log") return reply(output, 200, App.readLogs(c).toByteArray(), "text/plain; charset=utf-8")
        if (h.path == "/_serene/helper") return reply(output, 200, JSONObject().put("running", Helper.running).put("word", Helper.word(c)).put("may", Debugging.mayTurnOn(c)).put("boot", Debugging.boot(c)).toString().toByteArray(), "application/json")
        if (h.path == "/_serene/debugging" && h.query("on") != null) Debugging.turnOn(c)
        if (h.path == "/_serene/debugging") return reply(output, 200, Debugging.look(c).toString().toByteArray(), "application/json")
        if (h.path == "/_serene/index") return Index.text(c, tree, h.query("was")).let { if (it == null) reply(output, 204) else reply(output, 200, it, "text/plain; charset=utf-8") }
        if (h.path == "/_serene/thumb") return (h.query("p")?.let { tree.file(it) }?.let { Index.small(it) }).let { if (it == null) reply(output, 404) else reply(output, 200, it, "image/jpeg") }
        val f = tree.file(h.path) ?: return reply(output, 403)
        when (h.method) {
            "OPTIONS" -> reply(output, 200)
            "PROPFIND" -> if (!f.exists()) reply(output, 404) else reply(output, 207, list(h.path, f, h["Depth"] != "0").toByteArray(), "application/xml; charset=utf-8")
            "GET" -> get(h, f, output)
            "MKCOL" -> reply(output, if (f.exists()) 405 else if (f.mkdir()) 201 else 409)
            "DELETE" -> if (tree.isRoot(f)) reply(output, 403) else if (!f.exists()) reply(output, 404) else { val gone = f.deleteRecursively(); scan(f); reply(output, if (gone) 204 else 403) }
            "MOVE" -> {
                val to = tree.file(Head.decode((h["Destination"] ?: "").substringAfter("://").let { if ("://" in (h["Destination"] ?: "")) "/" + it.substringAfter('/', "") else it }))
                when {
                    tree.isRoot(f) || to == null -> reply(output, 403)
                    !f.exists() -> reply(output, 404)
                    // only the letters' size changed: the same file for the storage, and no name in use
                    to.exists() && !(to.parentFile == f.parentFile && to.name.equals(f.name, true) && to.name != f.name) -> reply(output, 412)
                    f.renameTo(to) || moved(f, to) -> { scan(f); scan(to); reply(output, 201) }
                    else -> reply(output, 409)
                }
            }
            else -> reply(output, 405)
        }
    }

    /** From the storage to a card there is no renaming. */
    private fun moved(f: File, to: File) = try { f.copyRecursively(to) && f.deleteRecursively() } catch (_: IOException) { to.deleteRecursively(); false }

    private fun scan(f: File) { MediaScannerConnection.scanFile(c, arrayOf(f.path), null, null) }

    private fun entry(path: String, f: File): String {
        val dir = f.isDirectory
        val kind = if (dir) "<d:resourcetype><d:collection/></d:resourcetype>" else "<d:resourcetype/><d:getcontentlength>${f.length()}</d:getcontentlength>"
        return "<d:response><d:href>${Head.encode(path)}${if (dir && !path.endsWith('/')) "/" else ""}</d:href><d:propstat><d:prop>$kind<d:getlastmodified>${date(f.lastModified())}</d:getlastmodified></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response>"
    }

    private fun list(path: String, f: File, inside: Boolean) = buildString {
        append("<?xml version=\"1.0\" encoding=\"utf-8\"?><d:multistatus xmlns:d=\"DAV:\">")
        append(entry(path.ifEmpty { "/" }, f))
        if (inside && f.isDirectory) for ((n, x) in tree.list(path)) if (!n.endsWith(Computer.PART)) append(entry(path.trimEnd('/') + "/" + n, x))
        append("</d:multistatus>")
    }

    private fun get(h: Head, f: File, to: OutputStream) {
        if (!f.isFile || !f.canRead()) return reply(to, if (f.isFile) 403 else 404)
        val size = f.length()
        val asked = h["Range"]
        val (from, length) = if (asked == null) 0L to size else Head.range(asked, size) ?: return reply(to, 416)
        FileInputStream(f).use { s ->
            s.channel.position(from)
            Head(if (asked == null) "HTTP/1.1 200 OK" else "HTTP/1.1 206 Partial Content").also {
                it["Content-Length"] = length
                it["Last-Modified"] = date(f.lastModified())
                if (asked != null) it["Content-Range"] = "bytes $from-${from + length - 1}/$size"
            }.write(to)
            Head.copy(s, to, length)
        }
    }

    private fun put(h: Head, input: InputStream, output: OutputStream) {
        val f = tree.file(h.path)
        val length = h.length
        if (f == null || length == null || tree.isRoot(f) || f.isDirectory || f.parentFile?.isDirectory != true) { skip(h, input); return reply(output, if (f?.parentFile?.isDirectory == false) 409 else 403) }
        val offset = h["X-Serene-Offset"]?.toLongOrNull() ?: 0
        val total = h["X-Serene-Total"]?.toLongOrNull() ?: length
        // a last piece said twice, because the answer to the first was lost: it is here, and whole
        if (offset > 0 && !File(f.parentFile, f.name + Computer.PART).exists() && (f.length() == total || whole[f.path] == total)) { skip(h, input); return reply(output, 201) }
        if (offset == 0L) whole.remove(f.path)
        // a piece that fails ends the connection, for its rest is still on the way; the computer asks again
        takePiece(f, offset, length, total, h["X-Serene-Free"] != null, input)?.let {
            whole[f.path] = total
            h["X-Serene-Modified"]?.toLongOrNull()?.let { t -> it.setLastModified(t * 1000) }
            scan(it)
        }
        reply(output, 201)
    }

    /** What was taken whole, by the name it was sent under: it may have got another one. */
    private val whole = java.util.concurrent.ConcurrentHashMap<String, Long>()

    /** Names with all these words, the newest first. */
    private fun search(words: String): JSONArray {
        val all = words.lowercase().split(' ').filter { it.isNotEmpty() }
        val found = mutableListOf<Pair<String, File>>()
        val until = System.currentTimeMillis() + 3000
        fun look(path: String, depth: Int) {
            for ((n, f) in tree.list(path)) {
                if (System.currentTimeMillis() > until || found.size > 400) return
                if (n.startsWith(".") || (depth == 0 && n == "Android")) continue
                val low = n.lowercase()
                if (all.isNotEmpty() && all.all { it in low }) found.add("$path/$n" to f)
                if (f.isDirectory && depth < 12) look("$path/$n", depth + 1)
            }
        }
        look("", 0)
        return JSONArray(found.sortedByDescending { it.second.lastModified() }.take(30).map { (p, f) -> JSONObject().put("n", f.name).put("p", p).put("d", f.isDirectory) })
    }

    companion object {
        const val PORT = 47812
        private val words = mapOf(200 to "OK", 201 to "Created", 204 to "No Content", 207 to "Multi-Status", 403 to "Forbidden", 404 to "Not Found", 405 to "Method Not Allowed", 409 to "Conflict", 412 to "Precondition Failed", 416 to "Range Not Satisfiable")
        fun date(ms: Long): String = SimpleDateFormat("EEE, dd MMM yyyy HH:mm:ss 'GMT'", Locale.US).apply { timeZone = TimeZone.getTimeZone("GMT") }.format(Date(ms))
    }
}
