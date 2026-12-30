package dev.serene.phone

import android.Manifest
import android.annotation.SuppressLint
import android.bluetooth.BluetoothClass
import android.bluetooth.BluetoothDevice
import android.bluetooth.BluetoothManager
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.content.pm.PackageManager
import android.net.wifi.WifiManager
import android.os.Build
import org.json.JSONArray
import org.json.JSONObject

/**
 * The Wi-Fi the owner chose for when this phone is beside the computer, which its Bluetooth tells: a phone stays in a weak Wi-Fi it knows
 * for as long as it hears it, and Android lets no app change that. The clipboard helper may (`Shell.kt`), so it is what does it.
 */
object HomeWifi {
    const val KEY = "wifi-beside-pc"
    /** Weaker than this (dBm) it is not worth changing to. */
    private const val WEAK = -78

    // ---- in the helper, with the rights of Android's shell

    /** Answers "wifi", or "wifi" and a name to change to, with a line of JSON. */
    fun answer(c: Context, line: String, evenIfThere: Boolean = false): JSONObject {
        val now = here(run("cmd wifi status"))
        val saved = saved(run("cmd wifi list-networks"))
        val a = JSONObject().put("here", now ?: "").put("all", JSONArray(saved.map { it.second }.distinct()))
        val want = Wire.unquote(line.substringAfter(' ', "")).ifEmpty { return a }
        val id = saved.firstOrNull { it.second == want }?.first
        val done = when {
            want == now && !evenIfThere -> "there"
            id == null -> "not saved"
            else -> {
                var heard = strength(run("cmd wifi list-scan-results"), want)
                if (heard == null) { run("cmd wifi start-scan"); Thread.sleep(6000); heard = strength(run("cmd wifi list-scan-results"), want) }
                if (heard == null || heard < WEAK) "far: $heard" else change(c, id)
            }
        }
        return a.put("done", done)
    }

    private fun run(command: String): String = ProcessBuilder(command.split(' ')).redirectErrorStream(true).start().run { inputStream.bufferedReader().readText().also { waitFor() } }

    private fun change(c: Context, id: Int): String {
        val w = c.getSystemService(Context.WIFI_SERVICE) as WifiManager
        return try {
            // it says who asks by its context, which must be the shell's
            WifiManager::class.java.getDeclaredField("mContext").apply { isAccessible = true }.set(w, c)
            WifiManager::class.java.methods.first { it.name == "connect" && it.parameterTypes.firstOrNull() == Int::class.javaPrimitiveType }.invoke(w, id, null)
            "changed"
        } catch (e: Exception) {
            @Suppress("DEPRECATION")
            if (try { w.enableNetwork(id, true) } catch (_: Exception) { false }) "changed, the old way" else "no: ${e.cause ?: e}"
        }
    }

    fun here(status: String) = status.lineSequence().firstNotNullOfOrNull { it.trim().removeSuffix("\r").takeIf { l -> l.startsWith("Wifi is connected to ") }?.substringAfter(" to ")?.trim('"') }

    /** Number and name of each network this phone knows. */
    fun saved(list: String) = list.lineSequence().mapNotNull { Regex("^(\\d+)\\s+(.*\\S)\\s+\\S+\\s*$").find(it)?.destructured?.let { (id, name) -> id.toInt() to name.trim('"') } }.toList()

    /** How well `name` is heard, the best of its stations. */
    fun strength(list: String, name: String) = list.lineSequence().mapNotNull { Regex("^\\s*[0-9a-fA-F:]{17}\\s+\\d+\\s+(-?\\d+)\\S*\\s+\\S+\\s+(.*?)\\s+\\[.*$").find(it)?.destructured }
        .filter { (_, n) -> n.trim('"') == name }.maxOfOrNull { (dbm, _) -> dbm.toInt() }

    // ---- in the app

    fun mayAskBluetooth(c: Context) = Build.VERSION.SDK_INT < 31 || c.checkSelfPermission(Manifest.permission.BLUETOOTH_CONNECT) == PackageManager.PERMISSION_GRANTED

    /** Whether a computer is connected over Bluetooth now. */
    @SuppressLint("MissingPermission")
    fun besideComputer(c: Context): Boolean = try {
        mayAskBluetooth(c) && c.getSystemService(BluetoothManager::class.java).adapter?.bondedDevices.orEmpty().any { d ->
            d.bluetoothClass?.majorDeviceClass == BluetoothClass.Device.Major.COMPUTER && (d.address in joined || BluetoothDevice::class.java.getMethod("isConnected").invoke(d) == true)
        }
    } catch (e: Exception) { App.log("bluetooth: $e"); joined.isNotEmpty() }

    /** What came by itself since this app runs, should Android not say. */
    private val joined = java.util.Collections.synchronizedSet(mutableSetOf<String>())

    class Listener(private val changed: () -> Unit) : BroadcastReceiver() {
        override fun onReceive(c: Context, i: Intent) {
            @Suppress("DEPRECATION") val d = i.getParcelableExtra<BluetoothDevice>(BluetoothDevice.EXTRA_DEVICE) ?: return
            try { if (i.action == BluetoothDevice.ACTION_ACL_CONNECTED && d.bluetoothClass?.majorDeviceClass == BluetoothClass.Device.Major.COMPUTER) joined.add(d.address) else joined.remove(d.address) } catch (_: SecurityException) { return }
            changed()
        }
        companion object { val filter get() = IntentFilter(BluetoothDevice.ACTION_ACL_CONNECTED).apply { addAction(BluetoothDevice.ACTION_ACL_DISCONNECTED) } }
    }

    /** Looks each minute while the computer is beside the phone; seldom when it could not change. */
    fun hold(c: Context, alive: () -> Boolean, wake: java.util.concurrent.BlockingQueue<Unit>) {
        var (wait, said) = 60L to ""
        while (alive()) {
            val want = App.prefs(c).getString(KEY, "").orEmpty()
            if (want.isNotEmpty() && Helper.running && besideComputer(c)) {
                val a = Helper.ask("wifi ${Wire.quote(want)}")
                val done = a?.optString("done") ?: "no answer"
                if (done != said) App.log("Wi-Fi beside the PC: $done")
                said = done
                wait = if (done == "there") 60 else minOf(wait * 2, 900)
            } else wait = 60
            if (wake.poll(wait, java.util.concurrent.TimeUnit.SECONDS) != null) { wait = 60; Thread.sleep(3000); wake.clear() }
        }
    }
}
