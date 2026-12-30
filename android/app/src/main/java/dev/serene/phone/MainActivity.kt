package dev.serene.phone

import android.Manifest
import android.annotation.SuppressLint
import android.content.ComponentName
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.provider.Settings
import androidx.activity.ComponentActivity
import androidx.activity.SystemBarStyle
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.graphics.luminance
import com.google.mlkit.vision.barcode.common.Barcode
import com.google.mlkit.vision.codescanner.GmsBarcodeScannerOptions
import com.google.mlkit.vision.codescanner.GmsBarcodeScanning
import org.json.JSONObject
import kotlin.concurrent.thread

class MainActivity : ComponentActivity() {
    internal var pairing by mutableStateOf("")
    /** Asked again each time the screen comes back: the owner may have been to Android's settings. */
    internal var allowed by mutableStateOf(0)
    /** The sea is at the top of the screen: Android's signs there are white. */
    internal var onSea by mutableStateOf(true)
    private val ask = registerForActivityResult(ActivityResultContracts.RequestMultiplePermissions()) { allowed++; LinkService.start(this) }
    private val askBluetooth = registerForActivityResult(ActivityResultContracts.RequestPermission()) { allowed++; if (it) chooseWifi() else say(this, "Without Bluetooth the phone does not know that it is beside your PC") }
    /** What the helper said of this phone's networks, while one is chosen. */
    internal var networks by mutableStateOf<JSONObject?>(null)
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

    internal fun scan() {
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
        androidx.compose.runtime.LaunchedEffect(light, onSea) {
            val clear = android.graphics.Color.TRANSPARENT
            val s = if (light) SystemBarStyle.light(clear, clear) else SystemBarStyle.dark(clear)
            enableEdgeToEdge(if (onSea) SystemBarStyle.dark(clear) else s, s)
        }
    }

    internal fun hearsNotices() = BuildConfig.NOTICES && (Settings.Secure.getString(contentResolver, "enabled_notification_listeners") ?: "").contains(packageName)

    /** Asks the helper for the networks this phone knows. The helper is the clipboard's, too: without it it is set up first. */
    internal fun chooseWifi() {
        if (!Helper.running) return if (Debugging.mayTurnOn(this) && !Now.online) say(this, "Your PC has to be there. Try again when it says Connected") else setUpHelper()
        if (!HomeWifi.mayAskBluetooth(this)) return askBluetooth.launch(Manifest.permission.BLUETOOTH_CONNECT)
        thread {
            val a = Helper.ask("wifi")
            runOnUiThread { if ((a?.optJSONArray("all")?.length() ?: 0) > 0) networks = a else {
                App.log("networks: $a")
                say(this, if (a == null) "Restart your phone once, then try again" else "Android did not say which networks this phone knows") // null: a helper from before this version
            } }
        }
    }

    /** The computer opens its window with the steps; here Android's own page for it. */
    internal fun setUpHelper() {
        val app = applicationContext
        thread {
            try { Computer.call(app, "POST /do", JSONObject().put("what", "helper")) } catch (_: Exception) { return@thread say(app, "The PC is not reachable right now") }
            say(app, if (Debugging.mayTurnOn(app)) "Starting it" else "Go on at your PC: it shows the steps")
            if (!Debugging.mayTurnOn(app)) runOnUiThread { try { startActivity(Intent(Settings.ACTION_APPLICATION_DEVELOPMENT_SETTINGS)) } catch (_: Exception) {} }
        }
    }

    internal fun files() {
        if (Build.VERSION.SDK_INT < 30) return permissions()
        try { startActivity(Intent(Settings.ACTION_MANAGE_APP_ALL_FILES_ACCESS_PERMISSION, Uri.parse("package:$packageName"))) } catch (_: Exception) { startActivity(Intent(Settings.ACTION_MANAGE_ALL_FILES_ACCESS_PERMISSION)) }
    }

    /** Android's page where the owner lets this app read notifications. */
    internal fun askNotices() {
        startActivity(if (Build.VERSION.SDK_INT >= 30) Intent(Settings.ACTION_NOTIFICATION_LISTENER_DETAIL_SETTINGS).putExtra(Settings.EXTRA_NOTIFICATION_LISTENER_COMPONENT_NAME, ComponentName(packageName, "dev.serene.phone.Notices").flattenToString()) else Intent(Settings.ACTION_NOTIFICATION_LISTENER_SETTINGS))
    }

    @SuppressLint("BatteryLife")
    internal fun askBattery() = startActivity(Intent(Settings.ACTION_REQUEST_IGNORE_BATTERY_OPTIMIZATIONS, Uri.parse("package:$packageName")))

    internal fun chosen(wifi: String) { App.prefs(this).edit().putString(HomeWifi.KEY, wifi).apply(); networks = null; allowed++; LinkService.start(this) }

    internal fun sendFiles() = pick.launch(arrayOf("*/*"))

    /** Gone here at once; the PC is told if it is there. */
    internal fun disconnect() {
        val app = applicationContext
        thread { try { Computer.call(app, "POST /unpair", JSONObject()) } catch (_: Exception) {}; Computer.remember(app, null); runOnUiThread { Now.paired = null; onSea = true; Now.online = false; stopService(Intent(app, LinkService::class.java)) } }
    }
}

/** Opens a file that came from the computer. */
fun show(c: android.content.Context, f: java.io.File) {
    val u = androidx.core.content.FileProvider.getUriForFile(c, "dev.serene.phone.files", f)
    val kind = android.webkit.MimeTypeMap.getSingleton().getMimeTypeFromExtension(f.extension.lowercase()) ?: "*/*"
    try { c.startActivity(Intent(Intent.ACTION_VIEW).setDataAndType(u, kind).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_ACTIVITY_NEW_TASK)) } catch (_: android.content.ActivityNotFoundException) { say(c, "No app here opens this file") }
}
