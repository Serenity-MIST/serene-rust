package dev.serene.phone

import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Slider
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import org.json.JSONObject
import java.io.IOException
import java.util.concurrent.LinkedBlockingQueue
import java.util.concurrent.TimeUnit
import kotlin.concurrent.thread
import kotlin.math.hypot

/** The connection the moves go over, for as long as the screen shows. Moves that wait are added up: late ones help nobody. */
private class Pad(c: android.content.Context) {
    private val all = LinkedBlockingQueue<String>()
    @Volatile private var on = true
    private val runs = thread(name = "pad") {
        while (on) try {
            Computer.input(c).use { pc ->
                while (on) {
                    var (x, y, w) = Triple(0f, 0f, 0f)
                    val out = StringBuilder()
                    fun moved() { if (x != 0f || y != 0f) out.append("m $x $y\n"); if (w != 0f) out.append("w $w\n"); x = 0f; y = 0f; w = 0f }
                    var l: String? = all.poll(20, TimeUnit.SECONDS)
                    while (l != null) {
                        val p = l.split(' ')
                        when (p[0]) { "m" -> { x += p[1].toFloat(); y += p[2].toFloat() }; "w" -> w += p[1].toFloat(); else -> { moved(); out.append(l).append('\n') } }
                        l = all.poll()
                    }
                    moved()
                    if (out.isEmpty()) out.append("\n") // still here
                    pc.output.write(out.toString().toByteArray())
                    pc.output.flush()
                }
            }
        } catch (_: InterruptedException) { return@thread } catch (e: IOException) { all.clear(); try { Thread.sleep(1500) } catch (_: InterruptedException) { return@thread } }
    }
    fun send(l: String) { all.offer(l) }
    fun end() { on = false; runs.interrupt() }
}

private fun act(c: android.content.Context, what: String, value: Any? = null) {
    val app = c.applicationContext
    thread {
        try {
            val v = JSONObject(Computer.call(app, "POST /do", JSONObject().put("what", what).put("value", value ?: JSONObject.NULL)))
            v.optJSONObject("state")?.let { s -> android.os.Handler(android.os.Looper.getMainLooper()).post { Now.state = s } }
        } catch (e: Exception) { say(app, "The PC is not reachable right now") }
    }
}

@Composable
fun Remote() {
    val c = LocalContext.current
    val pad = remember { Pad(c.applicationContext) }
    DisposableEffect(Unit) { onDispose { pad.end() } }
    val s = Now.state
    val colors = MaterialTheme.colorScheme
    LaunchedEffect(Now.online) {
        while (true) { // what plays may change meanwhile
            try { val v = JSONObject(kotlinx.coroutines.withContext(kotlinx.coroutines.Dispatchers.IO) { Computer.call(c, "GET /state") }); Now.state = v } catch (_: IOException) {}
            kotlinx.coroutines.delay(5000)
        }
    }
    Column(Modifier.fillMaxSize().imePadding().padding(horizontal = 16.dp, vertical = 8.dp), Arrangement.spacedBy(10.dp)) {
        Box(Modifier.fillMaxWidth().weight(1f).clip(round).background(colors.surfaceContainer).pointerInput(Unit) { touch(pad::send) }, Alignment.Center) {
            Dim("Slide to move, tap to click\nTwo fingers: scroll, tap for the right button\nHold, then slide to drag")
        }
        var typed by remember { mutableStateOf("") }
        OutlinedTextField(typed, { typed = it }, Modifier.fillMaxWidth(), singleLine = true, placeholder = { Text("Type on the PC") }, keyboardOptions = KeyboardOptions(imeAction = ImeAction.Send),
            keyboardActions = KeyboardActions(onSend = { if (typed.isEmpty()) pad.send("k enter") else pad.send("t $typed"); typed = "" }),
            trailingIcon = { Row { TextButton({ pad.send("k back") }) { Text("⌫", fontSize = 20.sp) }; TextButton({ pad.send("k enter") }) { Text("⏎", fontSize = 20.sp) } } })
        Card(Modifier.fillMaxWidth()) {
            val title = s.optString("title")
            if (title.isNotEmpty()) Text(title + s.optString("artist").let { if (it.isEmpty()) "" else "  ·  $it" }, fontWeight = FontWeight.SemiBold, maxLines = 1, overflow = TextOverflow.Ellipsis)
            Row(Modifier.fillMaxWidth(), Arrangement.SpaceEvenly, Alignment.CenterVertically) {
                IconButton({ act(c, "previous") }) { Icon(Icons.previous, "Previous") }
                IconButton({ act(c, "play") }) { Icon(if (s.optBoolean("playing")) Icons.pause else Icons.play, "Play or pause", Modifier.size(32.dp), tint = colors.primary) }
                IconButton({ act(c, "next") }) { Icon(Icons.next, "Next") }
                IconButton({ act(c, "lock") }) { Icon(Icons.lock, "Lock the PC") }
                IconButton({ act(c, "sleep"); say(c, "The PC goes to sleep") }) { Icon(Icons.moon, "Sleep") }
            }
            Row(verticalAlignment = Alignment.CenterVertically) {
                var level by remember(s) { mutableStateOf(s.optInt("volume", 50).toFloat()) }
                IconButton({ act(c, "mute") }) { Icon(Icons.volume, "Mute", tint = if (s.optBoolean("muted")) colors.onSurfaceVariant.copy(alpha = .4f) else colors.onSurface) }
                Slider(level, { level = it }, Modifier.weight(1f), valueRange = 0f..100f, onValueChangeFinished = { act(c, "volume", level.toInt()) })
            }
        }
    }
}

/** Fingers to moves. */
private suspend fun androidx.compose.ui.input.pointer.PointerInputScope.touch(send: (String) -> Unit) = awaitEachGesture {
    val first = awaitFirstDown()
    first.consume()
    val began = first.uptimeMillis
    var (gone, fingers, drags) = Triple(0f, 1, false)
    var now = began
    while (true) {
        // a finger that rests on one place, then slides, drags
        val e = if (!drags && gone < 12 && fingers == 1) withTimeoutOrNull(maxOf(1L, 350 - (now - began))) { awaitPointerEvent() } else awaitPointerEvent()
        if (e == null) { drags = true; send("d l"); continue }
        now = e.changes.maxOf { it.uptimeMillis }
        val down = e.changes.filter { it.pressed }
        if (down.isEmpty()) break
        fingers = maxOf(fingers, down.size)
        val d = down.map { it.position - it.previousPosition }.reduce { a, b -> a + b } / down.size.toFloat()
        gone += hypot(d.x, d.y)
        e.changes.forEach { it.consume() }
        if (gone < 12) continue // a trembling finger is no move
        if (down.size >= 2) { if (d.y != 0f) send("w ${d.y * 2.2f}") }
        else if (fingers == 1) {
            // slow ones exactly, quick ones far
            val k = (0.7f + hypot(d.x, d.y) / 22f).coerceAtMost(3f)
            if (d.x != 0f || d.y != 0f) send("m ${d.x * k} ${d.y * k}")
        }
    }
    if (drags) send("u l") else if (gone < 12 && now - began < 400) { val b = if (fingers >= 2) "r" else "l"; send("d $b"); send("u $b") }
}
