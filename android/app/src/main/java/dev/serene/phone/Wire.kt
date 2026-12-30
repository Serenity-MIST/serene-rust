package dev.serene.phone

import java.io.EOFException
import java.io.IOException
import java.io.InputStream
import java.io.OutputStream
import java.net.URLDecoder

/** As much HTTP/1.1 as this app and the computer need of each other: the same as `plugins/serene-link/src/http.rs`. */
class Head(var first: String, val fields: MutableList<Pair<String, String>> = mutableListOf()) {
    operator fun get(name: String) = fields.firstOrNull { it.first.equals(name, true) }?.second
    operator fun set(name: String, value: Any) { fields.removeAll { it.first.equals(name, true) }; fields.add(name to value.toString()) }
    val length get() = this["Content-Length"]?.trim()?.toLongOrNull()
    val method get() = first.substringBefore(' ')
    val target get() = first.split(' ').getOrElse(1) { "" }
    val path get() = decode(target.substringBefore('?'))
    val status get() = first.split(' ').getOrNull(1)?.toIntOrNull() ?: 0

    fun query(name: String) = target.substringAfter('?', "").split('&').firstOrNull { it.substringBefore('=') == name && '=' in it }?.let { decode(it.substringAfter('=').replace('+', ' ')) }

    fun write(to: OutputStream) {
        val out = StringBuilder(first).append("\r\n")
        for ((n, v) in fields) out.append(n).append(": ").append(v).append("\r\n")
        to.write(out.append("\r\n").toString().toByteArray())
    }

    companion object {
        /** `+` stays a plus, as in a path. */
        fun decode(s: String): String = try { URLDecoder.decode(s.replace("+", "%2B"), "UTF-8") } catch (_: IllegalArgumentException) { s }

        fun encode(s: String) = buildString {
            for (b in s.toByteArray()) {
                val c = (b.toInt() and 255).toChar()
                if (c in 'a'..'z' || c in 'A'..'Z' || c in '0'..'9' || c in "-._~/") append(c) else append('%').append("%02X".format(b.toInt() and 255))
            }
        }

        private fun line(from: InputStream, most: Int): String? {
            val out = java.io.ByteArrayOutputStream()
            while (true) {
                val b = from.read()
                if (b < 0) { if (out.size() == 0) return null; throw EOFException() }
                if (b == '\n'.code) return out.toString("UTF-8").trimEnd('\r')
                out.write(b)
                if (out.size() > most) throw IOException("a line without an end")
            }
        }

        /** The next line of a stream of them; null at its end. */
        fun next(from: InputStream) = line(from, 1 shl 20)

        /** The next head; null when the other side is done. `from` has to be buffered. */
        fun read(from: InputStream): Head? {
            val head = Head(line(from, 32 shl 10) ?: return null)
            while (true) {
                val l = line(from, 32 shl 10) ?: throw EOFException()
                if (l.isEmpty()) return head
                if (head.fields.size > 100) throw IOException("too many fields")
                val at = l.indexOf(':')
                if (at < 1) throw IOException("a line without a name")
                head.fields.add(l.take(at).trim() to l.substring(at + 1).trim())
            }
        }

        fun all(from: InputStream, length: Long, most: Long): ByteArray {
            if (length > most) throw IOException("too long")
            val b = ByteArray(length.toInt())
            var at = 0
            while (at < b.size) { val n = from.read(b, at, b.size - at); if (n < 0) throw EOFException(); at += n }
            return b
        }

        /** Copies exactly `length` bytes; `each` hears how many there were so far. */
        fun copy(from: InputStream, to: OutputStream, length: Long, each: (Long) -> Unit = {}) {
            val b = ByteArray(256 shl 10)
            var left = length
            while (left > 0) {
                val n = from.read(b, 0, minOf(left, b.size.toLong()).toInt())
                if (n < 0) throw EOFException()
                to.write(b, 0, n)
                left -= n
                each(length - left)
            }
        }

        /** `bytes=5-` or `bytes=5-9` of a file with `size` bytes: from where and how much. */
        fun range(text: String, size: Long): Pair<Long, Long>? {
            val (a, b) = text.trim().removePrefix("bytes=").split('-').takeIf { it.size == 2 && text.trim().startsWith("bytes=") } ?: return null
            val from = a.toLongOrNull() ?: return null
            val to = if (b.isEmpty()) size - 1 else minOf(b.toLongOrNull() ?: return null, size - 1)
            return if (from <= to) from to to - from + 1 else null
        }
    }
}

/** Small things both ends of a connection say. */
object Wire {
    fun random(bytes: Int): String = ByteArray(bytes).also { java.security.SecureRandom().nextBytes(it) }.joinToString("") { "%02x".format(it) }

    /** That one knows `word`, without saying it. */
    fun proof(word: String, about: String): String = javax.crypto.Mac.getInstance("HmacSHA256").run { init(javax.crypto.spec.SecretKeySpec(word.toByteArray(), "HmacSHA256")); doFinal(about.toByteArray()) }.joinToString("") { "%02x".format(it) }

    fun same(a: String, b: String) = java.security.MessageDigest.isEqual(a.toByteArray(), b.toByteArray())

    /** A text of several lines as one. */
    fun quote(s: String): String = java.util.Base64.getEncoder().encodeToString(s.toByteArray())
    fun unquote(s: String): String = try { java.util.Base64.getDecoder().decode(s).decodeToString() } catch (_: IllegalArgumentException) { "" }

    /** Null at the end, or when it is longer than `most`. */
    fun line(from: InputStream, most: Int): String? {
        val b = java.io.ByteArrayOutputStream()
        while (true) {
            val c = from.read()
            if (c < 0) return null
            if (c == '\n'.code) return b.toString("UTF-8")
            if (b.size() >= most) return null
            b.write(c)
        }
    }
}
