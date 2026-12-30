package dev.serene.phone

import android.app.Notification
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.BroadcastReceiver
import android.content.ClipData
import android.content.ClipDescription
import android.content.ClipboardManager
import android.content.ContentUris
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.content.pm.ServiceInfo
import android.database.ContentObserver
import android.media.AudioAttributes
import android.media.AudioManager
import android.media.MediaPlayer
import android.media.RingtoneManager
import android.media.ToneGenerator
import android.net.ConnectivityManager
import android.net.Network
import android.net.NetworkCapabilities
import android.net.NetworkRequest
import android.net.Uri
import android.net.wifi.WifiManager
import android.os.BatteryManager
import android.os.Build
import android.os.Handler
import android.os.IBinder
import android.os.Looper
import android.os.PowerManager
import android.provider.MediaStore
import org.json.JSONObject
import java.io.IOException
import java.util.concurrent.Executors
import java.util.concurrent.LinkedBlockingQueue
import java.util.concurrent.TimeUnit
import kotlin.concurrent.thread

/**
 * Keeps the connection to the computer while this phone is at home, and this phone's files open for it. Away from home nothing is
 * tried: it waits until Android says that there is a Wi-Fi.
 */
class LinkService : Service() {
    private val main = Handler(Looper.getMainLooper())
    private val work = Executors.newSingleThreadExecutor()
    private val photos = Executors.newSingleThreadExecutor()
    private val wake = LinkedBlockingQueue<Unit>()
    @Volatile private var running = true
    @Volatile private var wifi = false
    @Volatile private var events: Connection? = null
    private var server: Server? = null
    private val lookAtWifi = LinkedBlockingQueue<Unit>()
    private val bluetooth = HomeWifi.Listener { lookAtWifi.offer(Unit) }

    override fun onBind(i: Intent?): IBinder? = null

    override fun onCreate() {
        super.onCreate()
        val n = note(App.LINK, "Serene", "Looking for the PC").setOngoing(true).build()
        if (Build.VERSION.SDK_INT >= 29) startForeground(1, n, ServiceInfo.FOREGROUND_SERVICE_TYPE_CONNECTED_DEVICE) else startForeground(1, n)
        val net = getSystemService(ConnectivityManager::class.java)
        // no internet needed: a home network counts without it, too
        net.registerNetworkCallback(NetworkRequest.Builder().removeCapability(NetworkCapabilities.NET_CAPABILITY_INTERNET).addTransportType(NetworkCapabilities.TRANSPORT_WIFI).addTransportType(NetworkCapabilities.TRANSPORT_ETHERNET).build(), network)
        if (App.prefs(this).getBoolean("any-network", false)) wifi = true // for the emulator, which has no Wi-Fi of its own
        val filter = IntentFilter(Intent.ACTION_BATTERY_CHANGED).apply { addAction(Intent.ACTION_SCREEN_ON); addAction(NotificationManager.ACTION_INTERRUPTION_FILTER_CHANGED) }
        registerReceiver(battery, filter)
        contentResolver.registerContentObserver(MediaStore.Images.Media.EXTERNAL_CONTENT_URI, true, pictures)
        contentResolver.registerContentObserver(MediaStore.Video.Media.EXTERNAL_CONTENT_URI, true, pictures)
        contentResolver.registerContentObserver(MediaStore.Files.getContentUri("external"), true, anyFile)
        thread(name = "link") { stay() }
        startServer()
        registerReceiver(bluetooth, HomeWifi.Listener.filter)
        thread(name = "home wifi") { HomeWifi.hold(this, { running }, lookAtWifi) }
        thread(name = "helper") { Helper.follow(this, { running }) { copied(it) } }
    }

    /** Copied in any app; the helper heard it (`Shell.kt`). */
    private fun copied(text: String) { if (Now.online && text.isNotEmpty() && App.prefs(this).getBoolean("helper-on", true)) work.execute { try { Computer.call(this, "POST /clip", JSONObject().put("text", text)) } catch (e: IOException) { App.log("copied: $e") } } }

    override fun onStartCommand(i: Intent?, flags: Int, id: Int): Int {
        when (i?.action) {
            STOP_RING -> ring(false)
            OPEN -> i.getStringExtra("address")?.let { startActivity(view(it)) }
            else -> { startServer(); lookAtWifi.offer(Unit); if (i?.action == AGAIN) hangUp(); wake.offer(Unit) }
        }
        return START_STICKY
    }

    override fun onDestroy() {
        running = false
        hangUp()
        wake.offer(Unit)
        lookAtWifi.offer(Unit)
        unregisterReceiver(bluetooth)
        server?.stop()
        ring(false)
        unregisterReceiver(battery)
        main.removeCallbacks(rest)
        if (awake.isHeld) awake.release()
        if (fast.isHeld) fast.release()
        contentResolver.unregisterContentObserver(pictures)
        contentResolver.unregisterContentObserver(anyFile)
        getSystemService(ConnectivityManager::class.java).unregisterNetworkCallback(network)
        work.shutdown(); photos.shutdown()
        super.onDestroy()
    }

    /** The files are open once the owner allowed this app to read them. */
    private fun startServer() {
        if (server != null || !App.mayReadFiles(this)) return
        try { server = Server(this, Tree.of(this), { Computer.paired(this)?.print }, ::asked).also { it.start() } } catch (e: IOException) { App.log("server: $e") }
    }

    /** Ends the connection that stays; `stay` makes a new one. The goodbye goes over the network, for which Android ends an app that says it on its main thread. */
    private fun hangUp() { val old = events ?: return; thread(name = "hang up") { try { old.close() } catch (e: Exception) { App.log("hang up: $e") } } }

    /** The computer wants something of this phone, which stays awake for it. `knock`: it has no connection, whatever this phone believes. */
    private fun asked(knock: Boolean) {
        stayAwake(60_000)
        if (knock) hangUp()
        if (knock || events == null) wake.offer(Unit)
    }

    private val awake by lazy { getSystemService(PowerManager::class.java).newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "serene:link").apply { setReferenceCounted(false) } }
    /** Wi-Fi at full speed, for a copy while the screen is off. */
    @Suppress("DEPRECATION")
    private val fast by lazy { getSystemService(WifiManager::class.java).createWifiLock(WifiManager.WIFI_MODE_FULL_HIGH_PERF, "serene:link").apply { setReferenceCounted(false) } }
    private val rest = Runnable { if (fast.isHeld) fast.release() }

    /** For this long and no longer, so that nothing is held for good. */
    private fun stayAwake(ms: Long) = try {
        awake.acquire(ms)
        if (!fast.isHeld) fast.acquire()
        main.removeCallbacks(rest)
        main.postDelayed(rest, ms)
    } catch (e: Exception) { App.log("awake: $e") }

    private val network = object : ConnectivityManager.NetworkCallback() {
        override fun onAvailable(n: Network) { wifi = true; stayAwake(20_000); wake.offer(Unit); lookAtWifi.offer(Unit) }
        override fun onLost(n: Network) { if (!App.prefs(this@LinkService).getBoolean("any-network", false)) wifi = false; hangUp() }
    }

    // ---- the connection that stays

    private fun stay() {
        var wait = 2L
        while (running) {
            if (Computer.paired(this) == null) { main.post { stopSelf() }; return }
            if (wifi) try {
                Computer.connect(this).use { pc ->
                    events = pc
                    pc.socket.soTimeout = 130_000 // the computer gives a sign of life each 50 s
                    if (pc.ask("GET /events").status == 403) { forgotten(); return }
                    wait = 2
                    online(true)
                    said = "" // a computer that started anew knows nothing
                    work.execute { about() }
                    photos.execute { newPictures() }
                    while (running) { val l = Head.next(pc.input) ?: break; if (l.length > 2) main.post { heard(JSONObject(l)) } }
                }
            } catch (e: Exception) { App.log("link: $e") }
            events = null
            online(false)
            if (!running) return
            // soon again at first, seldom later; at once when a network comes, the screen goes on or the computer knocks
            wake.clear()
            wake.poll(if (wifi) wait else 3600, TimeUnit.SECONDS)
            wait = minOf(wait * 2, 60)
        }
    }

    private fun online(on: Boolean) = main.post {
        Now.online = on
        val name = Now.paired?.name ?: "PC"
        getSystemService(NotificationManager::class.java).notify(1, note(App.LINK, if (on) "Connected to $name" else "$name is not here", if (on) "Your files and clipboard go both ways" else "It connects by itself when both are at home").setOngoing(true).build())
    }

    private fun forgotten() { Computer.remember(this, null); main.post { Now.paired = null; Now.online = false; stopSelf() } }

    /** Something the computer says. */
    private fun heard(v: JSONObject) {
        when (v.optString("t")) {
            "state" -> v.optJSONObject("state")?.let { Now.state = it; App.prefs(this).edit().putString("state", it.toString()).apply() }
            "clip" -> clip(v.optString("text"))
            "ring" -> ring(true)
            "open" -> offer(v.optString("address"))
            "quiet" -> quiet(v.optBoolean("on"))
            "answer" -> Replies.send(this, v.optString("key"), v.optString("text"))
            "helper" -> App.prefs(this).edit().putBoolean("helper-on", v.optBoolean("on", true)).apply()
            "debugging" -> debugging()
            "unpaired" -> forgotten()
        }
    }

    private fun clip(text: String) {
        val d = ClipData.newPlainText(FROM_PC, text)
        if (Build.VERSION.SDK_INT >= 33) d.description.extras = android.os.PersistableBundle().apply { putBoolean(ClipDescription.EXTRA_IS_SENSITIVE, false) }
        getSystemService(ClipboardManager::class.java).setPrimaryClip(d)
        val t = text.trim()
        if ((t.startsWith("https://") || t.startsWith("http://")) && t.none { it.isWhitespace() }) offer(t)
    }

    private fun view(address: String) = Intent(Intent.ACTION_VIEW, Uri.parse(address)).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)

    /** A page from the computer: a tap goes on with it here. */
    private fun offer(address: String) {
        val scheme = Uri.parse(address).scheme
        if (scheme != "https" && scheme != "http") return
        val go = PendingIntent.getActivity(this, 2, view(address), PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE)
        getSystemService(NotificationManager::class.java).notify(2, note(App.NEWS, "Carry on here", address).setContentIntent(go).setAutoCancel(true).build())
    }

    /** The computer starts the clipboard helper, for which its owner has to switch something on. */
    private fun debugging() {
        val go = PendingIntent.getActivity(this, 4, Intent(android.provider.Settings.ACTION_APPLICATION_DEVELOPMENT_SETTINGS).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK), PendingIntent.FLAG_IMMUTABLE)
        getSystemService(NotificationManager::class.java).notify(4, note(App.NEWS, "Copied text to the PC by itself", "Tap, then switch on Wireless debugging").setContentIntent(go).setAutoCancel(true).build())
    }

    // ---- quiet on one is quiet on both

    private fun quiet(on: Boolean) {
        val n = getSystemService(NotificationManager::class.java)
        if (!n.isNotificationPolicyAccessGranted || on == isQuiet()) return
        n.setInterruptionFilter(if (on) NotificationManager.INTERRUPTION_FILTER_PRIORITY else NotificationManager.INTERRUPTION_FILTER_ALL)
    }

    private fun isQuiet() = getSystemService(NotificationManager::class.java).currentInterruptionFilter.let { it != NotificationManager.INTERRUPTION_FILTER_ALL && it != NotificationManager.INTERRUPTION_FILTER_UNKNOWN }

    // ---- what this phone says about itself

    @Volatile private var said = ""
    private val battery = object : BroadcastReceiver() {
        override fun onReceive(c: Context, i: Intent) {
            // somebody took the phone: no waiting for the next try
            if (i.action == Intent.ACTION_SCREEN_ON) { if (events == null) wake.offer(Unit); return }
            if (i.action == NotificationManager.ACTION_INTERRUPTION_FILTER_CHANGED && Now.online && getSystemService(NotificationManager::class.java).isNotificationPolicyAccessGranted) {
                val on = isQuiet()
                work.execute { try { Computer.call(c, "POST /do", JSONObject().put("what", "quiet").put("value", on)) } catch (e: IOException) { App.log("quiet: $e") } }
            }
            if (Now.online) work.execute { about() }
        }
    }

    private fun about() {
        val b = registerReceiver(null, IntentFilter(Intent.ACTION_BATTERY_CHANGED)) ?: return
        val level = b.getIntExtra(BatteryManager.EXTRA_LEVEL, 0) * 100 / b.getIntExtra(BatteryManager.EXTRA_SCALE, 100).coerceAtLeast(1)
        val v = JSONObject().put("battery", level).put("charging", b.getIntExtra(BatteryManager.EXTRA_PLUGGED, 0) != 0).put("quiet", isQuiet())
        if (App.mayReadFiles(this)) try { v.put("files", Index.stamp(this)) } catch (e: Exception) { App.log("index: $e") }
        if (v.toString() == said && events != null) return // the battery says something every few seconds, mostly its temperature
        try { Computer.call(this, "POST /about", v); said = v.toString() } catch (e: IOException) { said = ""; App.log("about: $e") }
    }

    // ---- new photos and screenshots

    private val pictures = object : ContentObserver(main) {
        private val look = Runnable { photos.execute { newPictures() } }
        override fun onChange(self: Boolean) { main.removeCallbacks(look); main.postDelayed(look, 1500) } // it says so many times for each
    }

    /** Some file came or went: the computer hears that its list is old. */
    private val anyFile = object : ContentObserver(main) {
        private val tell = Runnable { if (Now.online) work.execute { about() } }
        override fun onChange(self: Boolean) { main.removeCallbacks(tell); main.postDelayed(tell, 4000) }
    }

    private fun newPictures() {
        val p = App.prefs(this)
        if (!Now.online || !p.getBoolean("photos", false) || !App.mayReadFiles(this)) return
        val since = p.getLong("photos-since", 0).takeIf { it > 0 } ?: (System.currentTimeMillis() / 1000).also { p.edit().putLong("photos-since", it).apply() }
        val what = arrayOf(MediaStore.MediaColumns._ID, MediaStore.MediaColumns.DISPLAY_NAME, MediaStore.MediaColumns.SIZE, MediaStore.MediaColumns.DATE_ADDED, MediaStore.MediaColumns.RELATIVE_PATH)
        val found = mutableListOf<Triple<Long, String, Pair<Uri, Long>>>()
        for (from in listOf(MediaStore.Images.Media.EXTERNAL_CONTENT_URI, MediaStore.Video.Media.EXTERNAL_CONTENT_URI)) {
            contentResolver.query(from, what, "${MediaStore.MediaColumns.DATE_ADDED} > ? AND ${MediaStore.MediaColumns.IS_PENDING} = 0", arrayOf(since.toString()), null)?.use { r ->
                while (r.moveToNext()) {
                    val where = r.getString(4) ?: ""
                    // what the camera took and what the screen showed, not every picture an app loads
                    if (where.startsWith("DCIM") || "creenshot" in where || "creen record" in where) found.add(Triple(r.getLong(3), r.getString(1) ?: continue, ContentUris.withAppendedId(from, r.getLong(0)) to r.getLong(2)))
                }
            }
        }
        for ((at, name, x) in found.sortedBy { it.first }) try {
            Computer.send(this, name, x.second, "photos", { contentResolver.openInputStream(x.first) ?: throw IOException("the picture is gone") })
            p.edit().putLong("photos-since", at).apply()
        } catch (e: IOException) { App.log("photo $name: $e"); return } // the rest when it connects again
    }

    // ---- find my phone

    private var player: MediaPlayer? = null
    private var beeps: ToneGenerator? = null
    private var loudness = -1

    private fun ring(on: Boolean) {
        val (sound, n) = getSystemService(AudioManager::class.java) to getSystemService(NotificationManager::class.java)
        player?.run { try { stop() } catch (_: IllegalStateException) {}; release() }
        player = null
        beeps?.release()
        beeps = null
        main.removeCallbacks(hush)
        if (!on) {
            if (loudness >= 0) sound.setStreamVolume(AudioManager.STREAM_ALARM, loudness, 0)
            loudness = -1
            n.cancel(3)
            return
        }
        // as an alarm: it is heard when the phone is silent, too
        if (loudness < 0) loudness = sound.getStreamVolume(AudioManager.STREAM_ALARM)
        sound.setStreamVolume(AudioManager.STREAM_ALARM, sound.getStreamMaxVolume(AudioManager.STREAM_ALARM), 0)
        try {
            player = MediaPlayer().apply {
                setAudioAttributes(AudioAttributes.Builder().setUsage(AudioAttributes.USAGE_ALARM).build())
                setDataSource(this@LinkService, RingtoneManager.getDefaultUri(RingtoneManager.TYPE_ALARM) ?: RingtoneManager.getDefaultUri(RingtoneManager.TYPE_RINGTONE))
                isLooping = true
                prepare()
                start()
            }
        } catch (e: Exception) { // a phone without any alarm sound beeps
            App.log("ring: $e")
            beeps = ToneGenerator(AudioManager.STREAM_ALARM, ToneGenerator.MAX_VOLUME).apply { startTone(ToneGenerator.TONE_CDMA_ALERT_CALL_GUARD, 60_000) }
        }
        val stop = PendingIntent.getService(this, 3, Intent(this, LinkService::class.java).setAction(STOP_RING), PendingIntent.FLAG_IMMUTABLE)
        n.notify(3, note(App.RING, "Here I am", "Tap to stop").setContentIntent(stop).setDeleteIntent(stop).setAutoCancel(true).setCategory(Notification.CATEGORY_ALARM).build())
        main.postDelayed(hush, 60_000)
    }
    private val hush = Runnable { ring(false) }

    private fun note(channel: String, title: String, text: String) = Notification.Builder(this, channel).setSmallIcon(R.drawable.ic_mark).setContentTitle(title).setContentText(text).setShowWhen(channel != App.LINK)
        .setContentIntent(PendingIntent.getActivity(this, 0, Intent(this, MainActivity::class.java), PendingIntent.FLAG_IMMUTABLE))
        .also { if (channel == App.LINK) it.addAction(Notification.Action.Builder(null, "Send clipboard", PendingIntent.getActivity(this, 1, Intent(this, ClipActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK), PendingIntent.FLAG_IMMUTABLE)).build()) }

    companion object {
        const val FROM_PC = "from the PC"
        const val STOP_RING = "stop-ring"
        const val OPEN = "open"
        /** Something changed that needs a new connection. */
        const val AGAIN = "again"

        fun start(c: Context, action: String? = null) {
            if (Computer.paired(c) == null) return
            try { c.startForegroundService(Intent(c, LinkService::class.java).setAction(action)) } catch (e: Exception) { App.log("start: $e") } // not allowed from the background right now
        }
    }
}

class BootReceiver : BroadcastReceiver() { override fun onReceive(c: Context, i: Intent) = LinkService.start(c) }
