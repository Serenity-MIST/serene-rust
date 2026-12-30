package dev.serene.phone

import android.os.PowerManager
import androidx.activity.compose.BackHandler
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Slider
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.em
import androidx.compose.ui.unit.sp
import java.io.IOException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.withContext
import org.json.JSONObject

/** Before a PC is connected. */
@Composable
internal fun MainActivity.Welcome() = Surface(Modifier.fillMaxSize(), color = MaterialTheme.colorScheme.background) {
    Column(Modifier.fillMaxSize()) {
        Sea(true, Modifier.fillMaxWidth().weight(1f)) {
            Text("Serene", Modifier.statusBarsPadding().padding(28.dp), color = Color.White, fontSize = 40.sp, letterSpacing = (-0.03).em, fontWeight = FontWeight.Bold)
        }
        Column(Modifier.fillMaxWidth().padding(horizontal = 24.dp).padding(top = 28.dp, bottom = 20.dp).navigationBarsPadding(), Arrangement.spacedBy(18.dp)) {
            Title("Connect your PC")
            Step(1, "On your PC open Serene Settings, then Phone")
            Step(2, "Choose \"Connect a phone\"")
            Step(3, "Scan the code it shows, in the same Wi-Fi")
            if (pairing.isNotEmpty()) Dim(pairing, lines = 8)
            Button({ scan() }, Modifier.fillMaxWidth().height(56.dp), shape = RoundedCornerShape(18.dp)) { Icon(Icons.code, null, Modifier.padding(end = 10.dp).size(20.dp)); Text("Scan the code", fontSize = 16.sp) }
            Dim("Everything stays at home: no account, no server. The app only asks GitHub whether there is a newer version of it.")
        }
    }
}

@Composable
private fun Step(n: Int, text: String) = Row(horizontalArrangement = Arrangement.spacedBy(14.dp), verticalAlignment = Alignment.CenterVertically) {
    val c = MaterialTheme.colorScheme
    Box(Modifier.size(30.dp).clip(CircleShape).background(c.secondaryContainer), Alignment.Center) { Text("$n", color = c.primary, fontSize = 14.sp, fontWeight = FontWeight.Bold) }
    Text(text, Modifier.weight(1f), color = c.onSurface, fontSize = 16.sp, lineHeight = 21.sp)
}

@Composable
internal fun MainActivity.Screens() {
    var at by rememberSaveable { mutableStateOf(0) }
    var over by rememberSaveable { mutableStateOf("") } // the page that lies over the three: settings, or a part of them
    if (at != 1) LaunchedEffect(Now.online) {
        while (true) { // what plays may change meanwhile
            try { Now.state = JSONObject(withContext(Dispatchers.IO) { Computer.call(applicationContext, "GET /state") }) } catch (_: IOException) {}
            delay(5000)
        }
    }
    SideEffect { onSea = at == 0 && over.isEmpty() }
    Surface(Modifier.fillMaxSize(), color = MaterialTheme.colorScheme.background) {
        AnimatedContent(over, transitionSpec = { (fadeIn(tween(220)) + slideInVertically(tween(260)) { it / 24 }) togetherWith fadeOut(tween(120)) }, label = "over") { o ->
            when (o) {
                "options" -> Options({ over = "muted" }) { over = "" }
                "muted" -> MutedScreen { over = "options" }
                else -> Column(Modifier.fillMaxSize()) {
                    BackHandler(at != 0) { at = 0 }
                    AnimatedContent(at, Modifier.weight(1f), transitionSpec = { fadeIn(tween(200)) togetherWith fadeOut(tween(100)) }, label = "tab") { t ->
                        when (t) { 0 -> Home { over = "options" }; 1 -> Files { at = 0 }; else -> Remote() }
                    }
                    Tabs(at) { at = it }
                }
            }
        }
    }
}

@Composable
private fun Tabs(at: Int, go: (Int) -> Unit) = Row(Modifier.fillMaxWidth().navigationBarsPadding().padding(start = 16.dp, end = 16.dp, top = 6.dp, bottom = 10.dp).clip(RoundedCornerShape(28.dp)).background(MaterialTheme.colorScheme.surfaceContainer).padding(6.dp),
    Arrangement.spacedBy(6.dp)) {
    listOf(Icons.home to "Home", Icons.folder to "Files", Icons.mouse to "Remote").forEachIndexed { i, (icon, name) ->
        val c = MaterialTheme.colorScheme
        val ground by animateColorAsState(if (at == i) c.secondaryContainer else Color.Transparent, label = "ground")
        val ink by animateColorAsState(if (at == i) c.primary else c.onSurfaceVariant, label = "ink")
        Row(Modifier.weight(1f).height(50.dp).clip(RoundedCornerShape(22.dp)).background(ground).selectable(at == i, role = Role.Tab) { go(i) }, Arrangement.spacedBy(8.dp, Alignment.CenterHorizontally), Alignment.CenterVertically) {
            Icon(icon, null, Modifier.size(22.dp), tint = ink)
            Text(name, color = ink, fontSize = 14.sp, fontWeight = FontWeight.SemiBold)
        }
    }
}

@Composable
private fun MainActivity.Home(options: () -> Unit) {
    val pc = Now.paired ?: return
    Column(Modifier.fillMaxSize().verticalScroll(rememberScrollState())) {
        Sea(Now.online, Modifier.fillMaxWidth().height(268.dp).clip(RoundedCornerShape(bottomStart = 32.dp, bottomEnd = 32.dp))) {
            Column(Modifier.statusBarsPadding().fillMaxWidth().padding(start = 24.dp, end = 12.dp, top = 8.dp)) {
                Row(Modifier.fillMaxWidth(), Arrangement.SpaceBetween, Alignment.CenterVertically) {
                    Row(Modifier.clip(CircleShape).background(Color.Black.copy(alpha = .22f)).padding(horizontal = 12.dp, vertical = 6.dp), Arrangement.spacedBy(8.dp), Alignment.CenterVertically) {
                        Box(Modifier.size(8.dp).clip(CircleShape).background(if (Now.online) Color(0xFF6BE39A) else Color(0xFFFFC46B)))
                        Text(if (Now.online) "Connected" else "Not here", color = Color.White, fontSize = 13.sp, fontWeight = FontWeight.SemiBold)
                    }
                    IconButton(options) { Icon(Icons.settings, "Settings", tint = Color.White) }
                }
                Text(pc.name, Modifier.padding(top = 10.dp, end = 90.dp), color = Color.White, fontSize = 32.sp, lineHeight = 36.sp, letterSpacing = (-0.02).em, fontWeight = FontWeight.Bold, maxLines = 2, overflow = TextOverflow.Ellipsis)
                if (!Now.online) Text("It connects by itself when both are in your Wi-Fi.", Modifier.padding(top = 6.dp, end = 90.dp), color = Color.White.copy(alpha = .8f), fontSize = 14.sp, lineHeight = 19.sp)
            }
        }
        Column(Modifier.fillMaxWidth().padding(16.dp), Arrangement.spacedBy(16.dp)) {
            Row(Modifier.fillMaxWidth(), Arrangement.spacedBy(4.dp)) {
                Quick(Icons.upload, "Send files", Modifier.weight(1f), true) { sendFiles() }
                Quick(Icons.paste, "Clipboard", Modifier.weight(1f)) { Send.clipboard(this@Home) }
                Quick(Icons.lock, "Lock PC", Modifier.weight(1f)) { act(this@Home, "lock") }
                Quick(Icons.moon, "Sleep", Modifier.weight(1f)) { act(this@Home, "sleep"); say(this@Home, "The PC goes to sleep") }
            }
            NewVersion()
            Missing()
            AnimatedVisibility(Now.online && Now.state.optString("title").isNotEmpty()) { Playing() }
            if (Now.copies.isNotEmpty()) Group {
                Row(Modifier.fillMaxWidth().padding(start = 16.dp, end = 8.dp), Arrangement.SpaceBetween, Alignment.CenterVertically) {
                    Text("Files on their way", color = MaterialTheme.colorScheme.onSurface, fontSize = 16.sp, fontWeight = FontWeight.SemiBold)
                    if (Now.copies.any { it.done || it.failed }) TextButton({ Now.copies.removeAll { it.done || it.failed } }) { Text("Clear") } else Spacer(Modifier.height(48.dp))
                }
                for (x in Now.copies.take(8)) CopyLine(x)
            }
        }
    }
}

/** What plays on the PC, and how loud. */
@Composable
internal fun Playing(m: Modifier = Modifier) {
    val c = LocalContext.current
    val s = Now.state
    val colors = MaterialTheme.colorScheme
    Card(m.fillMaxWidth()) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Badge(Icons.music, Hue.pink, 48)
            Column(Modifier.weight(1f).padding(horizontal = 14.dp)) {
                Text(s.optString("title").ifEmpty { "Nothing plays" }, color = colors.onSurface, fontSize = 16.sp, fontWeight = FontWeight.SemiBold, maxLines = 1, overflow = TextOverflow.Ellipsis)
                Dim(s.optString("artist").ifEmpty { "On your PC" }, lines = 1)
            }
            IconButton({ act(c, "previous") }, Modifier.size(40.dp)) { Icon(Icons.previous, "Previous", tint = colors.onSurface) }
            Box(Modifier.size(44.dp).clip(CircleShape).background(colors.primary), Alignment.Center) {
                IconButton({ act(c, "play") }) { Icon(if (s.optBoolean("playing")) Icons.pause else Icons.play, "Play or pause", tint = colors.onPrimary) }
            }
            IconButton({ act(c, "next") }, Modifier.size(40.dp)) { Icon(Icons.next, "Next", tint = colors.onSurface) }
        }
        Row(Modifier.padding(top = 6.dp), verticalAlignment = Alignment.CenterVertically) {
            var level by remember(s) { mutableStateOf(s.optInt("volume", 50).toFloat()) }
            IconButton({ act(c, "mute") }) { Icon(Icons.volume, "Mute", tint = if (s.optBoolean("muted")) colors.onSurfaceVariant.copy(alpha = .4f) else colors.onSurface) }
            Slider(level, { level = it }, Modifier.weight(1f), valueRange = 0f..100f, onValueChangeFinished = { act(c, "volume", level.toInt()) })
        }
    }
}

@Composable
private fun MainActivity.CopyLine(x: Copy) {
    val hue = if (x.failed) Hue.red else if (x.done) Hue.green else Hue.blue
    Line(if (x.done) Icons.check else if (x.up) Icons.upload else Icons.download, x.name, if (x.failed) "It broke off. Try again: it goes on where it was." else if (x.done) (if (x.up) "On the PC" else "In Download/Serene") else "${(x.share * 100).toInt()} %", hue,
        x.file?.let { f -> { show(this, f) } })
    if (!x.done && !x.failed) LinearProgressIndicator({ x.share }, Modifier.fillMaxWidth().padding(start = 70.dp, end = 16.dp, bottom = 10.dp))
}

/** What Android has not allowed yet, and what that costs. */
@Composable
private fun MainActivity.Missing() {
    allowed
    val files = !App.mayReadFiles(this)
    val sleeps = !getSystemService(PowerManager::class.java).isIgnoringBatteryOptimizations(packageName)
    val notices = BuildConfig.NOTICES && !hearsNotices()
    val stops = Debugging.mayTurnOn(this) && Debugging.endsWithWifi(this)
    if (files || sleeps || notices || stops) Group("Finish setting up") {
        if (files) Line(Icons.folder, "Open this phone's files on the PC", "Without it the phone does not show in Serene Files.", Hue.orange, { files() }) { Allow { files() } }
        if (sleeps) Line(Icons.moon, "Stay connected with the screen off", "Otherwise Android cuts the connection.", Hue.purple, { askBattery() }) { Allow { askBattery() } }
        if (notices) Line(Icons.bell, "Messages and calls on the PC", "You can answer them there.", Hue.red, { askNotices() }) { Allow { askNotices() } }
        KeepOn()
    }
}

@Composable
private fun Allow(click: () -> Unit) = Button(click, contentPadding = PaddingValues(horizontal = 16.dp)) { Text("Allow", fontSize = 14.sp) }

@Composable
internal fun MainActivity.NewVersion() {
    val v = Update.version ?: return
    Group {
        Line(Icons.download, "Serene $v is here", Update.trouble.ifEmpty { "You have ${BuildConfig.VERSION_NAME}. Your PC stays connected." }, MaterialTheme.colorScheme.primary) {
            if (Update.share !in 0f..1f) Button({ Update.install(this@NewVersion) }) { Text(if (Update.trouble.isEmpty()) "Update" else "Try again", fontSize = 14.sp) }
        }
        if (Update.share in 0f..1f) LinearProgressIndicator({ Update.share }, Modifier.fillMaxWidth().padding(start = 70.dp, end = 16.dp, bottom = 12.dp))
    }
}

/** The top of a page that lies over the others. */
@Composable
internal fun Over(title: String, back: () -> Unit, content: @Composable ColumnScope.() -> Unit) {
    BackHandler(onBack = back)
    Column(Modifier.fillMaxSize().statusBarsPadding()) {
        Row(Modifier.fillMaxWidth().padding(start = 8.dp, end = 16.dp, top = 8.dp, bottom = 8.dp), Arrangement.spacedBy(4.dp), Alignment.CenterVertically) {
            IconButton(back) { Icon(Icons.back, "Back", tint = MaterialTheme.colorScheme.onBackground) }
            Title(title)
        }
        content()
    }
}
