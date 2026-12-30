package dev.serene.phone

import android.app.Activity
import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.pm.PackageInstaller
import android.os.Build
import android.os.Handler
import android.os.Looper
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import org.json.JSONObject
import java.io.IOException
import java.net.HttpURLConnection
import java.net.URL
import kotlin.concurrent.thread

/**
 * A newer version of this app, from the releases of Serene Shell. Android itself makes sure that it is ours: it takes an update only when it
 * is signed with the same key.
 */
object Update {
    private const val LATEST = "https://api.github.com/repos/Serenity-MIST/serene-rust/releases/latest"
    private const val EACH = 6 * 3600_000L
    private val main = Handler(Looper.getMainLooper())

    /** The newer version, once one was found. */
    var version by mutableStateOf<String?>(null); private set
    /** How far the download is; below 0: there is none. */
    var share by mutableStateOf(-1f); private set
    var trouble by mutableStateOf(""); private set
    private var address = ""
    var looking by mutableStateOf(false); private set
    /** How the last look the owner asked for ended. */
    var said by mutableStateOf(""); private set

    /** What the newest version brought, and which one that is. */
    fun news(c: Context): Pair<String, String>? = App.prefs(c).run { getString("news-of", null)?.let { it to plain(getString("news", "").orEmpty()) } }?.takeIf { it.second.isNotEmpty() }

    /** The marks of Markdown gone: "## New" is "New", "- **a** [b](c)" is "•  a b". */
    fun plain(s: String) = s.lines().joinToString("\n") { l ->
        l.trimEnd().replace(Regex("^#+\\s*"), "").replace(Regex("^(\\s*)[-*]\\s+"), "$1•  ").replace(Regex("\\[([^]]*)]\\([^)]*\\)"), "$1").replace("**", "").replace("`", "")
    }.trim()

    /** `v0.1.10` is newer than `0.1.9`. */
    fun newer(there: String, here: String): Boolean {
        fun parts(s: String): List<Int>? = s.removePrefix("v").split('.').map { it.toIntOrNull() ?: return null }
        val (a, b) = (parts(there) ?: return false) to (parts(here) ?: return false)
        for (i in 0 until maxOf(a.size, b.size)) { val d = a.getOrElse(i) { 0 } - b.getOrElse(i) { 0 }; if (d != 0) return d > 0 }
        return false
    }

    fun look(c: Context, asked: Boolean = false) {
        val p = App.prefs(c)
        if (looking || version != null || !asked && System.currentTimeMillis() - p.getLong("looked", 0) in 0 until EACH) return
        looking = true; said = ""
        thread(name = "update") {
            var end = ""
            try {
                val r = JSONObject((URL(LATEST).openConnection() as HttpURLConnection).run { connectTimeout = 8000; readTimeout = 8000; inputStream.use { it.readBytes().decodeToString() } })
                val (v, files) = r.getString("tag_name") to r.getJSONArray("assets")
                p.edit().putLong("looked", System.currentTimeMillis()).putString("news-of", v.removePrefix("v")).putString("news", r.optString("body").take(20_000)).apply()
                end = "You have the newest version"
                val mine = if (BuildConfig.NOTICES) "Serene-full.apk" else "Serene.apk"
                val at = (0 until files.length()).map { files.getJSONObject(it) }.firstOrNull { it.getString("name") == mine }?.getString("browser_download_url") ?: return@thread
                if (newer(v, BuildConfig.VERSION_NAME)) main.post { address = at; version = v.removePrefix("v") }
            } catch (e: Exception) { App.log("update: $e"); end = "GitHub could not be reached. Is there an internet connection?" }
            finally { main.post { looking = false; if (asked) said = end } }
        }
    }

    fun install(a: Activity) {
        if (share >= 0) return
        share = 0f; trouble = ""
        val c = a.applicationContext
        thread(name = "update") {
            try {
                val i = c.packageManager.packageInstaller
                val how = PackageInstaller.SessionParams(PackageInstaller.SessionParams.MODE_FULL_INSTALL).apply {
                    setAppPackageName(c.packageName)
                    if (Build.VERSION.SDK_INT >= 31) setRequireUserAction(PackageInstaller.SessionParams.USER_ACTION_NOT_REQUIRED)
                }
                val id = i.createSession(how)
                i.openSession(id).use { s ->
                    val from = URL(address).openConnection() as HttpURLConnection
                    from.connectTimeout = 10_000; from.readTimeout = 30_000
                    if (from.responseCode != 200) throw IOException("the download says ${from.responseCode}")
                    val size = from.contentLengthLong
                    s.openWrite("serene.apk", 0, size).use { to ->
                        from.inputStream.use { f ->
                            val b = ByteArray(128 shl 10)
                            var done = 0L
                            while (true) {
                                val n = f.read(b)
                                if (n < 0) break
                                to.write(b, 0, n); done += n
                                if (size > 0) main.post { share = done.toFloat() / size }
                            }
                            if (size > 0 && done != size) throw IOException("it broke off")
                        }
                        s.fsync(to)
                    }
                    val told = PendingIntent.getBroadcast(c, 5, Intent(c, UpdateReceiver::class.java), PendingIntent.FLAG_UPDATE_CURRENT or (if (Build.VERSION.SDK_INT >= 31) PendingIntent.FLAG_MUTABLE else 0))
                    s.commit(told.intentSender)
                }
            } catch (e: Exception) { App.log("update: $e"); ended("It could not be downloaded. Is there an internet connection?") }
        }
    }

    fun ended(why: String) = main.post { share = -1f; trouble = why }
}

/** What Android says to the installation. Done well, this app is ended and started anew, and hears nothing of it. */
class UpdateReceiver : BroadcastReceiver() {
    override fun onReceive(c: Context, i: Intent) {
        when (val s = i.getIntExtra(PackageInstaller.EXTRA_STATUS, PackageInstaller.STATUS_FAILURE)) {
            PackageInstaller.STATUS_PENDING_USER_ACTION -> {
                @Suppress("DEPRECATION")
                val ask = i.getParcelableExtra<Intent>(Intent.EXTRA_INTENT) ?: return Update.ended("Android did not ask.").let {}
                Update.ended("")
                c.startActivity(ask.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
            }
            PackageInstaller.STATUS_SUCCESS -> {}
            else -> {
                App.log("update: $s ${i.getStringExtra(PackageInstaller.EXTRA_STATUS_MESSAGE)}")
                Update.ended(if (s == PackageInstaller.STATUS_FAILURE_CONFLICT || s == PackageInstaller.STATUS_FAILURE_INCOMPATIBLE) "This app was signed with an older key. Uninstall it once, then install the new one from your PC." else if (s == PackageInstaller.STATUS_FAILURE_ABORTED) "" else "Android did not take it ($s).")
            }
        }
    }
}
