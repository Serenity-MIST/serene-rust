package dev.serene.phone

import android.content.Context
import android.net.nsd.NsdManager
import android.net.nsd.NsdServiceInfo
import android.provider.Settings
import org.json.JSONObject
import java.net.NetworkInterface
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit

/** Where Android's own "Wireless debugging" of this phone listens. The ports are others each time, and only it announces them. */
object Debugging {
    private const val CONNECT = "_adb-tls-connect._tcp"
    private const val PAIR = "_adb-tls-pairing._tcp"

    /** The computer was allowed it once, over this very debugging: from then on it is switched on without anybody, the phone locked or not. */
    fun mayTurnOn(c: Context) = c.checkSelfPermission(android.Manifest.permission.WRITE_SECURE_SETTINGS) == android.content.pm.PackageManager.PERMISSION_GRANTED

    /** This start of the phone and this app: the computer starts the helper by itself at once for each new one, else hours later. */
    fun boot(c: Context) = "${Settings.Global.getInt(c.contentResolver, Settings.Global.BOOT_COUNT, 0)} ${BuildConfig.VERSION_NAME} ${if (endsWithWifi(c)) "" else "stays"}"

    /** Without USB debugging Android ends the helper together with wireless debugging, each time the Wi-Fi goes. */
    fun endsWithWifi(c: Context) = Settings.Global.getInt(c.contentResolver, Settings.Global.ADB_ENABLED, 0) == 0

    /** The owner said yes. False: Android did not let us. */
    fun keepOn(c: Context): Boolean {
        try { Settings.Global.putInt(c.contentResolver, Settings.Global.ADB_ENABLED, 1) } catch (e: SecurityException) { App.log("debugging: $e") }
        return !endsWithWifi(c)
    }

    fun turnOn(c: Context) {
        if (!mayTurnOn(c) || Settings.Global.getInt(c.contentResolver, "adb_wifi_enabled", 0) == 1) return
        try { Settings.Global.putInt(c.contentResolver, "adb_wifi_enabled", 1); App.log("debugging: on"); Thread.sleep(1500) } catch (e: SecurityException) { App.log("debugging: $e") }
    }

    fun look(c: Context): JSONObject {
        val nsd = c.getSystemService(NsdManager::class.java)
        val ports = ConcurrentHashMap<String, Int>()
        val here = NetworkInterface.getNetworkInterfaces().asSequence().flatMap { it.inetAddresses.asSequence() }.map { it.hostAddress?.substringBefore('%') }.toSet()
        val first = CountDownLatch(1)
        val finders = listOf(CONNECT, PAIR).map { kind ->
            object : NsdManager.DiscoveryListener {
                override fun onServiceFound(s: NsdServiceInfo) {
                    @Suppress("DEPRECATION")
                    nsd.resolveService(s, object : NsdManager.ResolveListener {
                        @Suppress("DEPRECATION")
                        override fun onServiceResolved(r: NsdServiceInfo) {
                            // another phone in the house may have it on, too
                            if (r.host?.hostAddress?.substringBefore('%') in here) { ports[kind] = r.port; if (kind == PAIR) first.countDown() }
                        }
                        override fun onResolveFailed(s: NsdServiceInfo, e: Int) = App.log("debugging: $e")
                    })
                }
                override fun onServiceLost(s: NsdServiceInfo) {}
                override fun onDiscoveryStarted(k: String) {}
                override fun onDiscoveryStopped(k: String) {}
                override fun onStartDiscoveryFailed(k: String, e: Int) {}
                override fun onStopDiscoveryFailed(k: String, e: Int) {}
            }.also { try { nsd.discoverServices(kind, NsdManager.PROTOCOL_DNS_SD, it) } catch (e: IllegalArgumentException) { App.log("debugging: $e") } }
        }
        first.await(2500, TimeUnit.MILLISECONDS)
        for (f in finders) try { nsd.stopServiceDiscovery(f) } catch (_: IllegalArgumentException) {}
        return JSONObject().put("connect", ports[CONNECT] ?: 0).put("pair", ports[PAIR] ?: 0)
    }
}
