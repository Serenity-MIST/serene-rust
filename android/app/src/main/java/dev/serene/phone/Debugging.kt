package dev.serene.phone

import android.content.Context
import android.net.nsd.NsdManager
import android.net.nsd.NsdServiceInfo
import org.json.JSONObject
import java.net.NetworkInterface
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit

/** Where Android's own "Wireless debugging" of this phone listens. The ports are others each time, and only it announces them. */
object Debugging {
    private const val CONNECT = "_adb-tls-connect._tcp"
    private const val PAIR = "_adb-tls-pairing._tcp"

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
