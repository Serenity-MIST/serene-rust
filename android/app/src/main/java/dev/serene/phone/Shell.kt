package dev.serene.phone

import android.content.AttributionSource
import android.content.ClipDescription
import android.content.ClipboardManager
import android.content.Context
import android.content.ContextWrapper
import android.os.Build
import android.os.Handler
import android.os.Looper
import java.io.InputStream
import java.io.OutputStream
import java.net.InetAddress
import java.net.ServerSocket
import java.net.Socket
import java.util.Collections
import kotlin.concurrent.thread
import kotlin.system.exitProcess

/**
 * Not part of the app while it runs: the computer starts this as a program of its own through wireless debugging, with the rights of
 * Android's shell, which may follow the clipboard. It tells the app each text that is copied, and nobody else: both prove that they know the
 * word the computer gave them. Android ends it when the phone restarts.
 *
 * `CLASSPATH=<the app> app_process / dev.serene.phone.Shell <word>`
 */
object Shell {
    private const val ME = "com.android.shell"

    private class ShellContext(base: Context) : ContextWrapper(base) {
        override fun getPackageName() = ME
        override fun getOpPackageName() = ME
        override fun getApplicationContext(): Context = this
        override fun getAttributionSource(): AttributionSource = AttributionSource.Builder(2000).setPackageName(ME).build()
        override fun getDeviceId() = 0
    }

    @JvmStatic
    fun main(a: Array<String>) {
        val word = a.firstOrNull() ?: exitProcess(2)
        // one is enough; the port says so
        val listen = try { ServerSocket(Helper.PORT, 4, InetAddress.getByName("127.0.0.1")) } catch (_: java.io.IOException) { exitProcess(3) }
        Looper.prepareMainLooper()
        val threads = Class.forName("android.app.ActivityThread")
        val system = threads.getDeclaredMethod("getSystemContext").invoke(threads.getDeclaredMethod("systemMain").invoke(null)) as Context
        val clip = ClipboardManager::class.java.getDeclaredConstructor(Context::class.java, Handler::class.java).apply { isAccessible = true }
            .newInstance(ShellContext(system), Handler(Looper.getMainLooper()))
        val apps = Collections.synchronizedList(mutableListOf<OutputStream>())
        clip.addPrimaryClipChangedListener {
            val c = try { clip.primaryClip } catch (_: SecurityException) { null } ?: return@addPrimaryClipChangedListener
            if (!wanted(c.description) || c.itemCount == 0) return@addPrimaryClipChangedListener
            val text = c.getItemAt(0).text?.toString()?.takeIf { it.isNotBlank() && it.length <= Helper.MOST } ?: return@addPrimaryClipChangedListener
            val line = (Wire.quote(text) + "\n").toByteArray()
            thread { synchronized(apps) { apps.removeAll { o -> try { o.write(line); o.flush(); false } catch (_: java.io.IOException) { true } } } }
        }
        thread {
            while (true) {
                val s = try { listen.accept() } catch (_: java.io.IOException) { exitProcess(4) }
                thread { try { s.soTimeout = 5000; if (Helper.serve(word, s.getInputStream(), s.getOutputStream())) apps.add(s.getOutputStream()) else s.close() } catch (_: java.io.IOException) { s.close() } }
            }
        }
        Looper.loop()
    }

    /** Not what came from the computer, and nothing a password manager marked. */
    private fun wanted(d: ClipDescription?): Boolean {
        if (d == null || d.label == LinkService.FROM_PC) return false
        return d.extras?.getBoolean(if (Build.VERSION.SDK_INT >= 33) ClipDescription.EXTRA_IS_SENSITIVE else "android.content.extra.IS_SENSITIVE") != true
    }
}

/** The app's side of it. */
object Helper {
    const val PORT = 47815
    const val MOST = 100_000

    /** Known to the app, the computer and the helper; made once. */
    fun word(c: Context): String = App.prefs(c).run { getString("helper", null) ?: Wire.random(24).also { edit().putString("helper", it).apply() } }

    @Volatile var running = false; private set

    /** The helper asks first, and answers what it is asked. */
    fun serve(word: String, from: InputStream, to: OutputStream): Boolean {
        val mine = Wire.random(16)
        to.write("$mine\n".toByteArray()); to.flush()
        val (proof, theirs) = (Wire.line(from, 200) ?: return false).split(' ').takeIf { it.size == 2 } ?: return false
        if (!Wire.same(proof, Wire.proof(word, "app $mine"))) return false
        to.write("${Wire.proof(word, "helper $theirs")}\n".toByteArray()); to.flush()
        return true
    }

    fun greet(word: String, from: InputStream, to: OutputStream): Boolean {
        val theirs = Wire.line(from, 200) ?: return false
        val mine = Wire.random(16)
        to.write("${Wire.proof(word, "app $theirs")} $mine\n".toByteArray()); to.flush()
        return Wire.same(Wire.line(from, 200) ?: return false, Wire.proof(word, "helper $mine"))
    }

    /** Each text the helper tells, until it or `alive` ends. Waits for one to be there. */
    fun follow(c: Context, alive: () -> Boolean, copied: (String) -> Unit) {
        while (alive()) {
            try {
                Socket(InetAddress.getByName("127.0.0.1"), PORT).use { s ->
                    s.soTimeout = 5000
                    if (greet(word(c), s.getInputStream(), s.getOutputStream())) {
                        s.soTimeout = 0
                        running = true
                        App.log("the helper runs")
                        while (alive()) copied(Wire.unquote(Wire.line(s.getInputStream(), MOST * 6 + 16) ?: break))
                    }
                }
            } catch (_: java.io.IOException) {}
            if (running) App.log("the helper ended")
            running = false
            Thread.sleep(4000)
        }
    }
}
