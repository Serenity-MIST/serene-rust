package dev.serene.phone

import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import java.io.IOException
import java.util.concurrent.LinkedBlockingQueue
import java.util.concurrent.TimeUnit
import kotlin.concurrent.thread
import kotlin.math.hypot
import org.json.JSONObject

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

internal fun act(c: android.content.Context, what: String, value: Any? = null) {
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
    val colors = MaterialTheme.colorScheme
    var known by remember { mutableStateOf(App.prefs(c).getBoolean("knows-pad", false)) } // how the fingers work is said until it was used
    Column(Modifier.fillMaxSize().statusBarsPadding().imePadding().padding(horizontal = 16.dp).padding(top = 12.dp, bottom = 6.dp), Arrangement.spacedBy(12.dp)) {
        val dot = colors.onSurfaceVariant.copy(alpha = .22f)
        Box(Modifier.fillMaxWidth().weight(1f).clip(RoundedCornerShape(32.dp)).background(colors.surfaceContainer).drawBehind {
            val gap = 26.dp.toPx()
            val (across, down) = Pair((size.width / gap).toInt(), (size.height / gap).toInt())
            for (x in 0..<across) for (y in 0..<down) drawCircle(dot, 1.2.dp.toPx(), Offset((size.width - (across - 1) * gap) / 2 + x * gap, (size.height - (down - 1) * gap) / 2 + y * gap))
        }.pointerInput(Unit) { touch { pad.send(it); if (!known) { known = true; App.prefs(c).edit().putBoolean("knows-pad", true).apply() } } }, Alignment.Center) {
            androidx.compose.animation.AnimatedVisibility(!known, enter = fadeIn(), exit = fadeOut()) {
                Column(Modifier.clip(round).background(colors.surfaceContainerHigh).padding(20.dp), Arrangement.spacedBy(10.dp), Alignment.CenterHorizontally) {
                    Badge(Icons.mouse, colors.primary, 52)
                    Text("Your PC's touchpad", color = colors.onSurface, fontSize = 17.sp, fontWeight = FontWeight.SemiBold)
                    Text("Slide to move, tap to click\nTwo fingers scroll, or tap for the right button\nHold, then slide to drag", color = colors.onSurfaceVariant, fontSize = 14.sp, lineHeight = 21.sp, textAlign = TextAlign.Center)
                }
            }
        }
        Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()), Arrangement.spacedBy(8.dp)) {
            for ((name, key) in listOf("Esc" to "esc", "Tab" to "tab", "Start" to "win", "←" to "left", "↑" to "up", "↓" to "down", "→" to "right"))
                Box(Modifier.height(40.dp).widthIn(min = 44.dp).clip(RoundedCornerShape(14.dp)).background(colors.surfaceContainerHigh).clickable { pad.send("k $key") }.padding(horizontal = 14.dp), Alignment.Center) {
                    Text(name, color = colors.onSurface, fontSize = 14.sp, fontWeight = FontWeight.Medium)
                }
        }
        var typed by remember { mutableStateOf("") }
        val enter = { if (typed.isEmpty()) pad.send("k enter") else pad.send("t $typed"); typed = "" }
        Pill(typed, { typed = it }, "Type on the PC", send = enter) {
            IconButton({ pad.send("k back") }) { Icon(Icons.rub, "Backspace", Modifier.size(22.dp), tint = colors.onSurface) }
            IconButton(enter) { Icon(Icons.enter, "Enter", Modifier.size(22.dp), tint = colors.primary) }
        }
        Playing()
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
