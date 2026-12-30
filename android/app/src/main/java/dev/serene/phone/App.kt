package dev.serene.phone

import android.app.Application
import android.app.NotificationChannel
import android.app.NotificationManager
import android.content.Context
import android.net.ConnectivityManager
import android.net.Network
import android.net.NetworkCapabilities
import android.net.NetworkRequest
import android.os.Environment
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import org.json.JSONObject

/** What the screens show. Changed on the main thread. */
object Now {
    var paired by mutableStateOf<Paired?>(null)
    var online by mutableStateOf(false)
    /** The computer's volume, what plays, its accent and look. */
    var state by mutableStateOf(JSONObject())
    val copies = mutableStateListOf<Copy>()
}

/** A file on its way, for the screen. */
class Copy(val name: String, val up: Boolean) {
    var share by mutableStateOf(0f)
    var failed by mutableStateOf(false)
    var file by mutableStateOf<java.io.File?>(null)
    var done by mutableStateOf(false)
}

class App : Application() {
    override fun onCreate() {
        super.onCreate()
        val n = getSystemService(NotificationManager::class.java)
        n.createNotificationChannel(NotificationChannel(LINK, "Connection to the PC", NotificationManager.IMPORTANCE_MIN).apply { setShowBadge(false) })
        n.createNotificationChannel(NotificationChannel(NEWS, "From the PC", NotificationManager.IMPORTANCE_DEFAULT))
        n.createNotificationChannel(NotificationChannel(RING, "Find my phone", NotificationManager.IMPORTANCE_HIGH).apply { setSound(null, null) })
        Now.paired = Computer.paired(this)
        getSystemService(ConnectivityManager::class.java).registerNetworkCallback(
            NetworkRequest.Builder().removeCapability(NetworkCapabilities.NET_CAPABILITY_INTERNET).addTransportType(NetworkCapabilities.TRANSPORT_WIFI).build(),
            object : ConnectivityManager.NetworkCallback() {
                override fun onAvailable(n: Network) { home = n }
                override fun onLost(n: Network) { if (home == n) home = null }
            })
        prefs(this).getString("state", null)?.let { Now.state = JSONObject(it) } // its colours at once, before it is reached
    }

    companion object {
        /** The Wi-Fi this phone is in. */
        @Volatile var home: Network? = null
        const val LINK = "link"
        const val NEWS = "news"
        const val RING = "ring"
        fun prefs(c: Context) = c.getSharedPreferences("serene", Context.MODE_PRIVATE)
        fun log(s: String) { android.util.Log.i("Serene", s) }

        fun mayReadFiles(c: Context) = if (android.os.Build.VERSION.SDK_INT >= 30) Environment.isExternalStorageManager()
            else c.checkSelfPermission(android.Manifest.permission.WRITE_EXTERNAL_STORAGE) == android.content.pm.PackageManager.PERMISSION_GRANTED
    }
}
