package dev.serene.phone

import android.app.Activity
import android.app.PendingIntent
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.provider.OpenableColumns
import android.service.quicksettings.TileService
import android.widget.Toast
import org.json.JSONObject
import kotlin.concurrent.thread

private val main = Handler(Looper.getMainLooper())
fun say(c: Context, s: String) { main.post { Toast.makeText(c.applicationContext, s, Toast.LENGTH_SHORT).show() } }

object Send {
    /** Runs until the last file is there, though the screen it began on is gone. */
    fun files(c: Context, all: List<Uri>, to: String = "inbox") {
        val app = c.applicationContext
        thread(name = "send") {
            var sent = 0
            for (u in all) {
                val (name, size) = about(app, u)
                val copy = Copy(name, true)
                main.post { Now.copies.add(0, copy) }
                try {
                    Computer.send(app, name, size, to, { app.contentResolver.openInputStream(u) ?: throw java.io.IOException("cannot read it") }) { at, of -> main.post { copy.share = at.toFloat() / of.coerceAtLeast(1) } }
                    sent++
                    main.post { copy.done = true }
                } catch (e: Exception) { App.log("send $name: $e"); main.post { copy.failed = true } }
            }
            say(app, if (sent == all.size) "On your PC" else "Not sent: ${all.size - sent}. Is the PC on and at home?")
        }
    }

    private fun about(c: Context, u: Uri): Pair<String, Long> {
        var (name, size) = "" to -1L
        try {
            c.contentResolver.query(u, null, null, null, null)?.use { r ->
                if (r.moveToFirst()) {
                    r.getColumnIndex(OpenableColumns.DISPLAY_NAME).takeIf { it >= 0 }?.let { name = r.getString(it) ?: "" }
                    r.getColumnIndex(OpenableColumns.SIZE).takeIf { it >= 0 && !r.isNull(it) }?.let { size = r.getLong(it) }
                }
            }
        } catch (_: Exception) {}
        if (name.isEmpty()) name = u.lastPathSegment?.substringAfterLast('/') ?: "file"
        // some programs do not say how long it is: counted then
        if (size < 0) size = c.contentResolver.openInputStream(u)?.use { s -> var n = 0L; val b = ByteArray(64 shl 10); while (true) { val r = s.read(b); if (r < 0) break; n += r }; n } ?: 0
        return name to size
    }

    fun text(c: Context, text: String) {
        val t = text.trim()
        // a shared page often comes as "Title https://..."
        val link = t.split(Regex("\\s+")).lastOrNull()?.takeIf { (it.startsWith("https://") || it.startsWith("http://")) }
        val app = c.applicationContext
        thread {
            try {
                if (link != null && t.length < 2000) Computer.call(app, "POST /open", JSONObject().put("address", link)) else Computer.call(app, "POST /clip", JSONObject().put("text", text))
                say(app, if (link != null && t.length < 2000) "Opened on your PC" else "Copied on your PC")
            } catch (e: Exception) { say(app, "The PC is not reachable right now") }
        }
    }

    fun clipboard(a: Activity) {
        val d = a.getSystemService(ClipboardManager::class.java).primaryClip
        val text = d?.takeIf { it.itemCount > 0 }?.getItemAt(0)?.coerceToText(a)?.toString()
        if (text.isNullOrBlank()) return say(a, "The clipboard is empty")
        if (d.description?.label == LinkService.FROM_PC) return say(a, "That is from your PC already")
        val app = a.applicationContext
        thread { try { Computer.call(app, "POST /clip", JSONObject().put("text", text)); say(app, "Copied on your PC") } catch (e: Exception) { say(app, "The PC is not reachable right now") } }
    }
}

/** "Share" in any app: files go into the computer's Downloads, a page opens there, a text is on its clipboard. */
class ShareActivity : Activity() {
    override fun onCreate(b: Bundle?) {
        super.onCreate(b)
        if (Computer.paired(this) == null) { say(this, "Connect a PC in Serene first"); return finish() }
        @Suppress("DEPRECATION")
        val files = when (intent.action) {
            Intent.ACTION_SEND -> listOfNotNull(intent.getParcelableExtra<Uri>(Intent.EXTRA_STREAM))
            Intent.ACTION_SEND_MULTIPLE -> intent.getParcelableArrayListExtra<Uri>(Intent.EXTRA_STREAM) ?: listOf()
            else -> listOf()
        }
        LinkService.start(this) // the app stays alive while it copies
        val text = intent.getStringExtra(Intent.EXTRA_TEXT)
        when {
            files.isNotEmpty() -> { files.forEach { try { grantUriPermission(packageName, it, Intent.FLAG_GRANT_READ_URI_PERMISSION) } catch (_: SecurityException) {} }; say(this, "Sending to your PC"); Send.files(this, files) }
            text != null -> Send.text(this, text)
        }
        finish()
    }
}

/** Android lets an app read the clipboard only while it is in front: this one is, for a moment, without anything to see. */
class ClipActivity : Activity() {
    override fun onWindowFocusChanged(has: Boolean) { if (has) { Send.clipboard(this); finish() } }
}

/** The tile in the quick settings. */
class ClipTile : TileService() {
    override fun onClick() {
        val i = Intent(this, ClipActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        if (Build.VERSION.SDK_INT >= 34) startActivityAndCollapse(PendingIntent.getActivity(this, 4, i, PendingIntent.FLAG_IMMUTABLE))
        else @Suppress("DEPRECATION", "StartActivityAndCollapseDeprecated") startActivityAndCollapse(i)
    }
}
