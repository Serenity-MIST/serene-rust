package dev.serene.phone

import android.app.Notification
import android.app.RemoteInput
import android.content.Context
import android.content.Intent
import android.os.Bundle
import android.service.notification.NotificationListenerService
import android.service.notification.StatusBarNotification
import org.json.JSONObject
import java.util.concurrent.Executors

/** What can be answered from the computer: the notification's own way to do it, as on the lock screen. */
object Replies {
    val all = object : LinkedHashMap<String, Notification.Action>() { override fun removeEldestEntry(e: MutableMap.MutableEntry<String, Notification.Action>) = size > 60 }

    fun send(c: Context, key: String, text: String) {
        val a = synchronized(all) { all[key] } ?: return say(c, "That message can't be answered any more")
        val i = Intent().addFlags(Intent.FLAG_RECEIVER_FOREGROUND)
        RemoteInput.addResultsToIntent(a.remoteInputs, i, Bundle().apply { a.remoteInputs.forEach { putCharSequence(it.resultKey, text) } })
        try { a.actionIntent.send(c, 0, i) } catch (e: Exception) { App.log("answer: $e") }
    }
}

/** Notifications and calls of this phone, on the computer too. */
class Notices : NotificationListenerService() {
    private val work = Executors.newSingleThreadExecutor()
    private val last = HashMap<String, String>()
    private var calling: String? = null

    private fun tell(v: JSONObject) { if (Now.online) work.execute { try { Computer.call(this, "POST /notice", v) } catch (e: Exception) { App.log("notice: $e") } } }

    override fun onNotificationPosted(s: StatusBarNotification) {
        val n = s.notification
        if (s.packageName in Muted.all(this)) return
        val e = n.extras
        val title = (e.getCharSequence(Notification.EXTRA_CONVERSATION_TITLE) ?: e.getCharSequence(Notification.EXTRA_TITLE) ?: "").toString()
        val text = (e.getCharSequence(Notification.EXTRA_BIG_TEXT) ?: e.getCharSequence(Notification.EXTRA_TEXT) ?: "").toString()
        if (n.category == Notification.CATEGORY_CALL && s.isOngoing) {
            // it rings while it wants to fill the screen; afterwards one talks
            val state = if (n.fullScreenIntent != null || (n.actions?.size ?: 0) > 1 && calling == null) "ringing" else "talking"
            if (calling != s.key) { calling = s.key; tell(JSONObject().put("kind", "call").put("state", state).put("who", title)) }
            return
        }
        if (s.packageName == packageName || s.isOngoing || n.flags and Notification.FLAG_GROUP_SUMMARY != 0 || title.isEmpty() && text.isEmpty()) return
        if (n.visibility == Notification.VISIBILITY_SECRET) return
        val r = Ranking()
        if (currentRanking.getRanking(s.key, r) && r.importance < android.app.NotificationManager.IMPORTANCE_DEFAULT) return // the silent ones stay here
        if (last.put(s.key, "$title\n$text") == "$title\n$text") return // told already: apps say it again for a new icon
        if (last.size > 200) last.clear()
        Muted.saw(this, s.packageName)
        val answer = n.actions?.firstOrNull { a -> a.remoteInputs?.any { it.allowFreeFormInput } == true }
        if (answer != null) synchronized(Replies.all) { Replies.all[s.key] = answer }
        val app = try { packageManager.getApplicationLabel(packageManager.getApplicationInfo(s.packageName, 0)).toString() } catch (_: Exception) { "" }
        tell(JSONObject().put("kind", "message").put("app", app).put("title", title).put("text", text.take(400)).put("key", if (answer != null) s.key else "").put("id", s.key))
    }

    override fun onNotificationRemoved(s: StatusBarNotification) {
        // read or cleared here: it goes from the computer's list, too. Cleared there, it stays here
        if (last.remove(s.key) != null) tell(JSONObject().put("kind", "gone").put("id", s.key))
        if (s.key == calling) { calling = null; tell(JSONObject().put("kind", "call").put("state", "over")) }
    }
}
