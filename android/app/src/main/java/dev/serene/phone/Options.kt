package dev.serene.phone

import android.app.NotificationManager
import android.content.Intent
import android.provider.Settings
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import org.json.JSONObject

/** The settings of the app: what goes to the PC, the Wi-Fi beside it, the app's own updates, and letting the PC go. */
@Composable
internal fun MainActivity.Options(mute: () -> Unit, back: () -> Unit) = Over("Settings", back) {
    allowed
    val p = App.prefs(this@Options)
    Column(Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(horizontal = 16.dp), Arrangement.spacedBy(16.dp)) {
        Updates()
        Group("With your PC") {
            var photos by rememberSaveable { mutableStateOf(p.getBoolean("photos", false)) }
            val turn = { on: Boolean -> photos = on; p.edit().putBoolean("photos", on).putLong("photos-since", System.currentTimeMillis() / 1000).apply() }
            Line(Icons.image, "Copy new photos to the PC", if (photos) "Into Pictures › Phone, screenshots too." else "The PC shows them anyway, without a copy.", Hue.purple, { turn(!photos) }) { Switch(photos, turn) }
            // optional, once: Android lets no app read the clipboard by itself, but a helper started over wireless debugging may
            Line(Icons.paste, "Copied text goes to the PC by itself", if (Helper.running) "Copy anything here, paste it there." else if (Debugging.mayTurnOn(this@Options)) "It starts by itself. Tap to start it now." else "Tap to set it up once, together with your PC.", Hue.blue,
                if (Helper.running) null else { { setUpHelper() } }) { if (Helper.running) Done() else Opens() }
            KeepOn()
            if (hearsNotices()) {
                val n = Muted.all(this@Options).size
                Line(Icons.bell, "Notifications on the PC", if (n == 0) "From every app" else if (n == 1) "From every app but one" else "From every app but $n", Hue.red, mute) { Opens() }
            }
            val quiet = getSystemService(NotificationManager::class.java).isNotificationPolicyAccessGranted
            Line(Icons.moon, "Quiet on one is quiet on both", if (quiet) "Do Not Disturb goes both ways." else "Tap to let Serene turn Do Not Disturb on and off.", Hue.teal, { startActivity(Intent(Settings.ACTION_NOTIFICATION_POLICY_ACCESS_SETTINGS)) }) { if (quiet) Done() else Opens() }
        }
        Group("At your desk") {
            val beside = p.getString(HomeWifi.KEY, "").orEmpty()
            Line(Icons.wifi, "Wi-Fi beside your PC", if (beside.isEmpty()) "Choose one. This phone goes back to it by itself while its Bluetooth is connected to your PC."
                else if (!HomeWifi.mayAskBluetooth(this@Options)) "$beside. Tap: it needs to know about Bluetooth." else if (!Helper.running) "$beside. It starts by itself. Tap to start it now."
                else if (Debugging.endsWithWifi(this@Options)) "$beside. One tap is missing: see \"Keep Serene's helper on\" above."
                else if (HomeWifi.besideComputer(this@Options)) "$beside. Bluetooth is connected to your PC now." else "$beside, while Bluetooth is connected to your PC.", Hue.green,
                { chooseWifi() }) { if (beside.isNotEmpty() && Helper.running) Done() else Opens() }
            networks?.let { ChooseWifi(it, beside) }
        }
        Group("Your PC") {
            var sure by remember { mutableStateOf(false) }
            Line(Icons.computer, Now.paired?.name ?: "PC", if (Now.online) "Connected" else "Not here now", Hue.blue)
            Line(Icons.close, "Disconnect this PC", "To connect it again you scan its code.", Hue.red, { sure = true })
            if (sure) AlertDialog({ sure = false }, { TextButton({ sure = false; disconnect() }) { Text("Disconnect", color = Hue.red) } }, dismissButton = { TextButton({ sure = false }) { Text("Cancel") } },
                title = { Text("Disconnect this PC?") }, text = { Text("Your files stay where they are.") })
        }
        Spacer(Modifier.navigationBarsPadding().padding(8.dp))
    }
}

/** Once, and it is the owner's to decide, for the switch is Android's and for cables, too. */
@Composable
internal fun MainActivity.KeepOn() {
    allowed
    if (!Debugging.mayTurnOn(this) || !Debugging.endsWithWifi(this)) return
    var ask by remember { mutableStateOf(false) }
    Line(Icons.paste, "Keep Serene's helper on", "Android stops it each time the Wi-Fi goes: copied text, and the way back to your Wi-Fi. One tap, once.", Hue.blue, { ask = true }) { Button({ ask = true }, contentPadding = PaddingValues(horizontal = 16.dp)) { Text("Keep on", fontSize = 14.sp) } }
    if (ask) AlertDialog({ ask = false }, { TextButton({ ask = false; if (Debugging.keepOn(this)) allowed++ else try { startActivity(Intent(Settings.ACTION_APPLICATION_DEVELOPMENT_SETTINGS)) } catch (_: Exception) {} }) { Text("Switch on") } }, dismissButton = { TextButton({ ask = false }) { Text("Cancel") } },
        title = { Text("Switch on USB debugging?") }, text = { Text("With it Android leaves the helper alone, and you see no more \"Wireless debugging\" when the Wi-Fi comes back. A PC on a cable can then control this phone, but only one you allow on the phone's screen. You can switch it off in Developer options.") })
}

/** This app's version, a look for a newer one, and what the newest brought. */
@Composable
private fun MainActivity.Updates() = Group("App update") {
    var news by remember { mutableStateOf(false) }
    val v = Update.version
    if (v != null) {
        val share = Update.share
        Line(Icons.download, "Serene $v is here", Update.trouble.ifEmpty { if (share in 0f..1f) "${(share * 100).toInt()} %" else "You have ${BuildConfig.VERSION_NAME}" }, MaterialTheme.colorScheme.primary) {
            if (share !in 0f..1f) Button({ Update.install(this@Updates) }) { Text(if (Update.trouble.isEmpty()) "Update" else "Try again", fontSize = 14.sp) }
        }
        if (share in 0f..1f) LinearProgressIndicator({ share }, Modifier.fillMaxWidth().padding(start = 70.dp, end = 16.dp, bottom = 12.dp))
    } else Line(Icons.check, "Serene ${BuildConfig.VERSION_NAME}", Update.said.ifEmpty { "It looks for a newer one by itself." }, Hue.green) {
        if (Update.looking) CircularProgressIndicator(Modifier.size(24.dp), strokeWidth = 2.5.dp) else OutlinedButton({ Update.look(this@Updates, true) }) { Text("Check", fontSize = 14.sp) }
    }
    val told = Update.looking.let { Update.news(this@Updates) } ?: return@Group // read anew after every look
    Line(Icons.file, "What's new in ${told.first}", "", Hue.orange, { news = true }) { Opens() }
    if (news) AlertDialog({ news = false }, { TextButton({ news = false }) { Text("Close") } }, title = { Text("Serene ${told.first}") }, text = {
        Text(told.second, Modifier.verticalScroll(rememberScrollState()), fontSize = 14.sp, lineHeight = 20.sp)
    })
}

@Composable
private fun MainActivity.ChooseWifi(a: JSONObject, now: String) {
    val here = a.optString("here")
    val all = a.getJSONArray("all").let { l -> List(l.length()) { l.getString(it) } }.sortedBy { it != here }
    AlertDialog({ networks = null }, { TextButton({ networks = null }) { Text("Cancel") } }, title = { Text("Wi-Fi beside your PC") }, text = {
        Column(Modifier.verticalScroll(rememberScrollState())) {
            for (s in listOf("") + all) Line(if (s.isEmpty()) Icons.close else Icons.wifi, s.ifEmpty { "None" }, if (s.isNotEmpty() && s == here) "Connected now" else "", if (s == now) MaterialTheme.colorScheme.primary else Hue.grey, { chosen(s) }) { if (s == now) Done() }
        }
    })
}
