package dev.serene.phone

import android.Manifest
import android.annotation.SuppressLint
import android.app.NotificationManager
import android.content.ComponentName
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.PowerManager
import android.provider.Settings
import androidx.activity.ComponentActivity
import androidx.activity.SystemBarStyle
import androidx.activity.compose.BackHandler
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.NavigationBarItemDefaults
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.google.mlkit.vision.barcode.common.Barcode
import com.google.mlkit.vision.codescanner.GmsBarcodeScannerOptions
import com.google.mlkit.vision.codescanner.GmsBarcodeScanning
import org.json.JSONObject
import kotlin.concurrent.thread

class MainActivity : ComponentActivity() {
    private var pairing by mutableStateOf("")
    /** Asked again each time the screen comes back: the owner may have been to Android's settings. */
    private var allowed by mutableStateOf(0)
    private val ask = registerForActivityResult(ActivityResultContracts.RequestMultiplePermissions()) { allowed++; LinkService.start(this) }
    private val askBluetooth = registerForActivityResult(ActivityResultContracts.RequestPermission()) { allowed++; if (it) chooseWifi() else say(this, "Without Bluetooth the phone does not know that it is beside your PC") }
    /** What the helper said of this phone's networks, while one is chosen. */
    private var networks by mutableStateOf<JSONObject?>(null)
    private val pick = registerForActivityResult(ActivityResultContracts.OpenMultipleDocuments()) { if (it.isNotEmpty()) Send.files(this, it) }

    override fun onCreate(b: Bundle?) {
        super.onCreate(b)
        enableEdgeToEdge()
        if (b == null) opened(intent)
        LinkService.start(this)
        setContent { Look { Bars(); if (Now.paired == null) Welcome() else Screens() } }
    }

    override fun onNewIntent(i: Intent) { super.onNewIntent(i); opened(i) }
    override fun onResume() { super.onResume(); allowed++; Update.look(this); LinkService.start(this) }

    private fun opened(i: Intent?) { i?.data?.takeIf { it.scheme == "serene" }?.let { pair(it.toString()) } }

    private fun pair(code: String) {
        pairing = "Connecting…"
        thread {
            try {
                val p = Computer.pair(this, code)
                App.prefs(this).edit().putLong("photos-since", System.currentTimeMillis() / 1000).apply()
                runOnUiThread { pairing = ""; Now.paired = p; LinkService.start(this, LinkService.AGAIN); permissions() }
            } catch (e: Refused) { runOnUiThread { pairing = "This code was used already. Close the window on the PC, open it again and scan the new code." } }
            catch (e: Exception) { App.log("pair: $e"); runOnUiThread { pairing = "The PC could not be reached. Are both in the same Wi-Fi, and is the window with the code still open?" } }
        }
    }

    private fun scan() {
        pairing = ""
        GmsBarcodeScanning.getClient(this, GmsBarcodeScannerOptions.Builder().setBarcodeFormats(Barcode.FORMAT_QR_CODE).build()).startScan()
            .addOnSuccessListener { it.rawValue?.let { c -> pair(c) } }
            .addOnFailureListener { pairing = "The scanner did not open: ${it.message}\nYou can also scan the code with your Camera app." }
    }

    private fun permissions() {
        val all = mutableListOf<String>()
        if (Build.VERSION.SDK_INT >= 33) all.add(Manifest.permission.POST_NOTIFICATIONS)
        if (Build.VERSION.SDK_INT < 30) all.add(Manifest.permission.WRITE_EXTERNAL_STORAGE)
        if (all.isNotEmpty()) ask.launch(all.toTypedArray())
    }

    /** Android's own signs at the top and bottom, readable on our ground: it follows the PC, not this phone. */
    @Composable
    private fun Bars() {
        val light = MaterialTheme.colorScheme.background.luminance() > .5f
        androidx.compose.runtime.LaunchedEffect(light) {
            val clear = android.graphics.Color.TRANSPARENT
            val s = if (light) SystemBarStyle.light(clear, clear) else SystemBarStyle.dark(clear)
            enableEdgeToEdge(s, s)
        }
    }

    @Composable
    private fun Welcome() {
        Column(Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(28.dp), Arrangement.spacedBy(16.dp, Alignment.CenterVertically)) {
            Icon(Icons.computer, null, Modifier.size(48.dp), tint = MaterialTheme.colorScheme.primary)
            Title("Connect your PC")
            Dim("On your PC open Serene Settings › Phone, and choose \"Connect a phone\". Then scan the code it shows. Your phone and PC have to be in the same Wi-Fi.", lines = 8)
            Button({ scan() }, Modifier.fillMaxWidth().height(52.dp)) { Text("Scan the code", fontSize = 16.sp) }
            if (pairing.isNotEmpty()) Dim(pairing, lines = 8)
            Dim("Everything stays at home: no account, no server. The app only asks GitHub whether there is a newer version of it.")
        }
    }

    @Composable
    private fun Screens() {
        var at by rememberSaveable { mutableStateOf(0) }
        var muting by rememberSaveable { mutableStateOf(false) }
        if (muting) return Box(Modifier.fillMaxSize().safeDrawingPadding()) { MutedScreen { muting = false } }
        Scaffold(containerColor = MaterialTheme.colorScheme.background, bottomBar = {
            NavigationBar(containerColor = MaterialTheme.colorScheme.background) {
                listOf(Icons.home to "Home", Icons.folder to "Files", Icons.mouse to "Remote").forEachIndexed { i, (icon, name) ->
                    NavigationBarItem(at == i, { at = i }, { Icon(icon, null) }, label = { Text(name) }, colors = NavigationBarItemDefaults.colors(selectedIconColor = MaterialTheme.colorScheme.primary))
                }
            }
        }) { p ->
            BackHandler(at != 0) { at = 0 }
            Box(Modifier.padding(p).fillMaxSize()) { when (at) { 0 -> Home({ muting = true }) { at = it }; 1 -> Files { at = 0 }; else -> Remote() } }
        }
    }

    @Composable
    private fun Home(mute: () -> Unit, go: (Int) -> Unit) {
        val pc = Now.paired ?: return
        Column(Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(horizontal = 16.dp), Arrangement.spacedBy(12.dp)) {
            Spacer(Modifier.height(4.dp))
            Title(pc.name, Modifier.padding(horizontal = 4.dp))
            Dim(if (Now.online) "Connected" else "Not here. It connects by itself when both are in your Wi-Fi.", Modifier.padding(horizontal = 4.dp))
            Missing()
            NewVersion()
            Row(Modifier.fillMaxWidth().height(IntrinsicSize.Max), Arrangement.spacedBy(12.dp)) {
                Big(Icons.folder, "Files on the PC", Modifier.weight(1f).fillMaxHeight()) { go(1) }
                Big(Icons.upload, "Send files", Modifier.weight(1f).fillMaxHeight()) { pick.launch(arrayOf("*/*")) }
            }
            Row(Modifier.fillMaxWidth().height(IntrinsicSize.Max), Arrangement.spacedBy(12.dp)) {
                Big(Icons.paste, "Send clipboard", Modifier.weight(1f).fillMaxHeight()) { Send.clipboard(this@MainActivity) }
                Big(Icons.mouse, "Touchpad and remote", Modifier.weight(1f).fillMaxHeight()) { go(2) }
            }
            if (Now.copies.isNotEmpty()) Card(Modifier.fillMaxWidth()) {
                Row(Modifier.fillMaxWidth(), Arrangement.SpaceBetween, Alignment.CenterVertically) {
                    Text("Copies", fontWeight = FontWeight.SemiBold)
                    if (Now.copies.any { it.done || it.failed }) TextButton({ Now.copies.removeAll { it.done || it.failed } }) { Text("Clear") }
                }
                for (x in Now.copies.take(8)) CopyLine(x)
            }
            Options(mute)
            Spacer(Modifier.height(16.dp))
        }
    }

    @Composable
    private fun CopyLine(x: Copy) {
        Line(if (x.done) Icons.check else if (x.up) Icons.upload else Icons.download, x.name, if (x.failed) "It broke off. Try again: it goes on where it was." else if (x.done) (if (x.up) "On the PC" else "In Download/Serene") else "", x.done,
            x.file?.let { f -> { show(this, f) } })
        if (!x.done && !x.failed) LinearProgressIndicator({ x.share }, Modifier.fillMaxWidth().padding(horizontal = 12.dp))
    }

    /** What Android has not allowed yet, and what that costs. */
    @Composable
    private fun Missing() {
        allowed
        if (!App.mayReadFiles(this)) Card(Modifier.fillMaxWidth()) {
            Line(Icons.folder, "Let the PC open this phone's files", "Without it the phone does not show in Serene Files, and new photos stay here.", true)
            Button({ files() }, Modifier.align(Alignment.End)) { Text("Allow") }
        }
        if (!getSystemService(PowerManager::class.java).isIgnoringBatteryOptimizations(packageName)) Card(Modifier.fillMaxWidth()) {
            Line(Icons.moon, "Stay connected while the screen is off", "Otherwise Android cuts the connection when the phone lies still.", true)
            @SuppressLint("BatteryLife")
            Button({ startActivity(Intent(Settings.ACTION_REQUEST_IGNORE_BATTERY_OPTIMIZATIONS, Uri.parse("package:$packageName"))) }, Modifier.align(Alignment.End)) { Text("Allow") }
        }
        if (BuildConfig.NOTICES && !hearsNotices()) Card(Modifier.fillMaxWidth()) {
            Line(Icons.computer, "Show messages and calls on the PC", "You can answer them there.", true)
            Button({
                val i = if (Build.VERSION.SDK_INT >= 30) Intent(Settings.ACTION_NOTIFICATION_LISTENER_DETAIL_SETTINGS).putExtra(Settings.EXTRA_NOTIFICATION_LISTENER_COMPONENT_NAME, ComponentName(packageName, "dev.serene.phone.Notices").flattenToString()) else Intent(Settings.ACTION_NOTIFICATION_LISTENER_SETTINGS)
                startActivity(i)
            }, Modifier.align(Alignment.End)) { Text("Allow") }
        }
    }

    private fun hearsNotices() = BuildConfig.NOTICES && (Settings.Secure.getString(contentResolver, "enabled_notification_listeners") ?: "").contains(packageName)

    /** Asks the helper for the networks this phone knows. The helper is the clipboard's, too: without it it is set up first. */
    private fun chooseWifi() {
        if (!Helper.running) return if (Debugging.mayTurnOn(this)) say(this, "Your PC has to be there. Try again when it says Connected") else setUpHelper()
        if (!HomeWifi.mayAskBluetooth(this)) return askBluetooth.launch(Manifest.permission.BLUETOOTH_CONNECT)
        thread {
            val a = Helper.ask("wifi")
            runOnUiThread { if ((a?.optJSONArray("all")?.length() ?: 0) > 0) networks = a else {
                App.log("networks: $a")
                say(this, if (a == null) "Restart your phone once, then try again" else "Android did not say which networks this phone knows") // null: a helper from before this version
            } }
        }
    }

    @Composable
    private fun ChooseWifi(a: JSONObject, now: String) {
        val here = a.optString("here")
        val all = a.getJSONArray("all").let { l -> List(l.length()) { l.getString(it) } }.sortedBy { it != here }
        fun take(s: String) { App.prefs(this).edit().putString(HomeWifi.KEY, s).apply(); networks = null; allowed++; LinkService.start(this) }
        androidx.compose.material3.AlertDialog({ networks = null }, { TextButton({ networks = null }) { Text("Cancel") } }, title = { Text("Wi-Fi beside your PC") }, text = {
            Column(Modifier.verticalScroll(rememberScrollState())) {
                for (s in listOf("") + all) Line(Icons.wifi, s.ifEmpty { "None" }, if (s.isNotEmpty() && s == here) "Connected now" else "", s == now, { take(s) }) { if (s == now) Icon(Icons.check, null, tint = MaterialTheme.colorScheme.primary) }
            }
        })
    }

    /** The computer opens its window with the steps; here Android's own page for it. */
    private fun setUpHelper() {
        val app = applicationContext
        thread {
            try { Computer.call(app, "POST /do", JSONObject().put("what", "helper")) } catch (_: Exception) { return@thread say(app, "The PC is not reachable right now") }
            say(app, "Go on at your PC: it shows the steps")
            if (!Debugging.mayTurnOn(app)) runOnUiThread { try { startActivity(Intent(Settings.ACTION_APPLICATION_DEVELOPMENT_SETTINGS)) } catch (_: Exception) {} }
        }
    }

    @Composable
    private fun NewVersion() {
        val v = Update.version ?: return
        Card(Modifier.fillMaxWidth()) {
            Line(Icons.download, "Serene $v is here", Update.trouble.ifEmpty { "You have ${BuildConfig.VERSION_NAME}. Your PC stays connected." }, true)
            if (Update.share in 0f..1f) LinearProgressIndicator({ Update.share }, Modifier.fillMaxWidth().padding(12.dp))
            else Button({ Update.install(this@MainActivity) }, Modifier.align(Alignment.End)) { Text(if (Update.trouble.isEmpty()) "Update" else "Try again") }
        }
    }

    private fun files() {
        if (Build.VERSION.SDK_INT < 30) return permissions()
        try { startActivity(Intent(Settings.ACTION_MANAGE_APP_ALL_FILES_ACCESS_PERMISSION, Uri.parse("package:$packageName"))) } catch (_: Exception) { startActivity(Intent(Settings.ACTION_MANAGE_ALL_FILES_ACCESS_PERMISSION)) }
    }

    @Composable
    private fun Options(mute: () -> Unit) {
        allowed
        val p = App.prefs(this)
        var photos by rememberSaveable { mutableStateOf(p.getBoolean("photos", false)) }
        val quiet = getSystemService(NotificationManager::class.java).isNotificationPolicyAccessGranted
        Card(Modifier.fillMaxWidth()) {
            Line(Icons.image, "Copy new photos to the PC", "Into Pictures › Phone, screenshots too. Off: the PC still shows them, without a copy.") {
                Switch(photos, { photos = it; p.edit().putBoolean("photos", it).putLong("photos-since", System.currentTimeMillis() / 1000).apply() })
            }
            // optional, once: Android lets no app read the clipboard by itself, but a helper started over wireless debugging may
            Line(Icons.paste, "Copied text goes to the PC by itself", if (Helper.running) "Copy anything here, paste it there." else if (Debugging.mayTurnOn(this@MainActivity)) "It starts when your PC is there." else "Optional: tap to set it up once, together with your PC. Until then, use Send clipboard.",
                click = if (Helper.running) null else { { setUpHelper() } }) { if (Helper.running) Icon(Icons.check, null, tint = MaterialTheme.colorScheme.primary) }
            if (hearsNotices()) {
                val n = Muted.all(this@MainActivity).size
                Line(Icons.computer, "Notifications on the PC", if (n == 0) "From every app. Tap to choose." else if (n == 1) "From every app but one. Tap to choose." else "From every app but $n. Tap to choose.", click = mute)
            }
            val beside = p.getString(HomeWifi.KEY, "").orEmpty()
            Line(Icons.wifi, "Wi-Fi beside your PC", if (beside.isEmpty()) "Choose one, and this phone goes back to it by itself while its Bluetooth is connected to your PC."
                else if (!HomeWifi.mayAskBluetooth(this@MainActivity)) "$beside. Tap: it needs to know about Bluetooth." else if (!Helper.running) "$beside. It starts when your PC is there."
                else if (HomeWifi.besideComputer(this@MainActivity)) "$beside. Bluetooth is connected to your PC now." else "$beside, while Bluetooth is connected to your PC.",
                click = { chooseWifi() }) { if (beside.isNotEmpty() && Helper.running) Icon(Icons.check, null, tint = MaterialTheme.colorScheme.primary) }
            networks?.let { ChooseWifi(it, beside) }
            Line(Icons.moon, "Quiet on one is quiet on both", if (quiet) "Do Not Disturb goes both ways." else "Tap to let Serene turn Do Not Disturb on and off.", click = { startActivity(Intent(Settings.ACTION_NOTIFICATION_POLICY_ACCESS_SETTINGS)) }) { if (quiet) Icon(Icons.check, null, tint = MaterialTheme.colorScheme.primary) }
            Line(Icons.computer, "Disconnect this PC", "Serene ${BuildConfig.VERSION_NAME}", click = {
                val app = applicationContext
                thread { try { Computer.call(app, "POST /unpair", JSONObject()) } catch (_: Exception) {}; Computer.remember(app, null); runOnUiThread { Now.paired = null; Now.online = false; stopService(Intent(app, LinkService::class.java)) } }
            })
        }
    }
}

/** Opens a file that came from the computer. */
fun show(c: android.content.Context, f: java.io.File) {
    val u = androidx.core.content.FileProvider.getUriForFile(c, "dev.serene.phone.files", f)
    val kind = android.webkit.MimeTypeMap.getSingleton().getMimeTypeFromExtension(f.extension.lowercase()) ?: "*/*"
    try { c.startActivity(Intent(Intent.ACTION_VIEW).setDataAndType(u, kind).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_ACTIVITY_NEW_TASK)) } catch (_: android.content.ActivityNotFoundException) { say(c, "No app here opens this file") }
}
