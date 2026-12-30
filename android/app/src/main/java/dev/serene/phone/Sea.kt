package dev.serene.phone

import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.lerp
import kotlin.math.PI
import kotlin.math.sin

/** Serene's sign as a landscape: a sun over a slow sea. By day the PC is there; without it the sun is down and it is night. White reads on it. */
@Composable
fun Sea(day: Boolean, m: Modifier = Modifier, content: @Composable BoxScope.() -> Unit) {
    val flow by rememberInfiniteTransition(label = "sea").animateFloat(0f, 1f, infiniteRepeatable(tween(14000, easing = LinearEasing), RepeatMode.Restart), label = "flow")
    val up by animateFloatAsState(if (day) 1f else 0f, tween(1400), label = "sun")
    val top by animateColorAsState(if (day) Color(0xFF3A43B8) else Color(0xFF161A33), tween(1400), label = "top")
    val low by animateColorAsState(if (day) Color(0xFF5B7BE0) else Color(0xFF283052), tween(1400), label = "low")
    Box(m.clipToBounds()) {
        Canvas(Modifier.matchParentSize()) {
            if (size.minDimension <= 0f) return@Canvas // a glow without a size is an error
            drawRect(Brush.verticalGradient(listOf(top, low)))
            val sun = Offset(size.width * .80f, size.height * (.86f - .25f * up)) // low enough to leave the name of the PC and the gear alone
            val r = size.minDimension * .11f
            drawCircle(Brush.radialGradient(listOf(Color.White.copy(alpha = .10f + .22f * up), Color.Transparent), sun, r * 3.4f), r * 3.4f, sun)
            drawCircle(lerp(Color(0xFF8790B8), Color(0xFFFDFDFF), up), r, sun)
            wave(.70f, .055f, 1.0f, flow, lerp(Color(0xFF323C66), Color(0xFF6CB0E4), up))
            wave(.79f, .050f, 1.4f, 1f - flow, lerp(Color(0xFF3B4775), Color(0xFF93CBF0), up))
            wave(.89f, .040f, 1.2f, flow, lerp(Color(0xFF475487), Color(0xFFC2E3F8), up))
        }
        content()
    }
}

/** `at` and `high` as shares of the height; `flow` from 0 to 1 is one whole wave to the side, so that it goes on without a jump. */
private fun DrawScope.wave(at: Float, high: Float, many: Float, flow: Float, color: Color) {
    val p = Path().apply { moveTo(0f, size.height) }
    val steps = 40
    for (i in 0..steps) {
        val x = i / steps.toFloat()
        p.lineTo(x * size.width, size.height * (at + high * sin((x * many + flow) * 2 * PI).toFloat()))
    }
    p.lineTo(size.width, size.height)
    p.close()
    drawPath(p, color)
}
