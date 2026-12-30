package dev.serene.phone

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.graphics.vector.addPathNodes
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

/** The computer's look: its accent, light or dark as it is there. */
@Composable
fun Look(content: @Composable () -> Unit) {
    val accent = try { Color(android.graphics.Color.parseColor(Now.state.optString("accent", "#4cc2ff"))) } catch (_: IllegalArgumentException) { Color(0xFF4CC2FF) }
    val on = if (accent.luminance() > 0.4f) Color(0xFF101010) else Color.White
    val colors = if (Now.state.optBoolean("light")) lightColorScheme(primary = accent, onPrimary = on, secondaryContainer = accent.copy(alpha = .18f), background = Color(0xFFF1F2F4), surface = Color(0xFFF1F2F4), surfaceContainer = Color.White, surfaceContainerHigh = Color(0xFFE7E8EB), onBackground = Color(0xFF1B1B1D), onSurface = Color(0xFF1B1B1D), onSurfaceVariant = Color(0xFF5F6066))
        else darkColorScheme(primary = accent, onPrimary = on, secondaryContainer = accent.copy(alpha = .22f), background = Color(0xFF191919), surface = Color(0xFF191919), surfaceContainer = Color(0xFF232325), surfaceContainerHigh = Color(0xFF2E2E31), onBackground = Color(0xFFEDEDED), onSurface = Color(0xFFEDEDED), onSurfaceVariant = Color(0xFF9C9CA1))
    MaterialTheme(colorScheme = colors, content = content)
}

object Icons {
    private fun of(name: String, path: String) = ImageVector.Builder(name, 24.dp, 24.dp, 24f, 24f).addPath(addPathNodes(path), fill = SolidColor(Color.White)).build()
    val home by lazy { of("home", "M10,20v-6h4v6h5v-8h3L12,3 2,12h3v8z") }
    val folder by lazy { of("folder", "M10,4H4c-1.1,0 -1.99,0.9 -1.99,2L2,18c0,1.1 0.9,2 2,2h16c1.1,0 2,-0.9 2,-2V8c0,-1.1 -0.9,-2 -2,-2h-8l-2,-2z") }
    val file by lazy { of("file", "M6,2c-1.1,0 -1.99,0.9 -1.99,2L4,20c0,1.1 0.89,2 1.99,2H18c1.1,0 2,-0.9 2,-2V8l-6,-6H6zM13,9V3.5L18.5,9H13z") }
    val image by lazy { of("image", "M21,19V5c0,-1.1 -0.9,-2 -2,-2H5c-1.1,0 -2,0.9 -2,2v14c0,1.1 0.9,2 2,2h14c1.1,0 2,-0.9 2,-2zM8.5,13.5l2.5,3.01L14.5,12l4.5,6H5l3.5,-4.5z") }
    val play by lazy { of("play", "M8,5v14l11,-7z") }
    val pause by lazy { of("pause", "M6,19h4V5H6v14zM14,5v14h4V5h-4z") }
    val next by lazy { of("next", "M6,18l8.5,-6L6,6v12zM16,6v12h2V6h-2z") }
    val previous by lazy { of("previous", "M6,6h2v12H6zM9.5,12l8.5,6V6z") }
    val volume by lazy { of("volume", "M3,9v6h4l5,5V4L7,9H3zM16.5,12c0,-1.77 -1.02,-3.29 -2.5,-4.03v8.05c1.48,-0.73 2.5,-2.25 2.5,-4.02z") }
    val lock by lazy { of("lock", "M18,8h-1V6c0,-2.76 -2.24,-5 -5,-5S7,3.24 7,6v2H6c-1.1,0 -2,0.9 -2,2v10c0,1.1 0.9,2 2,2h12c1.1,0 2,-0.9 2,-2V10c0,-1.1 -0.9,-2 -2,-2zM15.1,8H8.9V6c0,-1.71 1.39,-3.1 3.1,-3.1s3.1,1.39 3.1,3.1v2z") }
    val moon by lazy { of("moon", "M12,3c-4.97,0 -9,4.03 -9,9s4.03,9 9,9 9,-4.03 9,-9c0,-0.46 -0.04,-0.92 -0.1,-1.36 -0.98,1.37 -2.58,2.26 -4.4,2.26 -2.98,0 -5.4,-2.42 -5.4,-5.4 0,-1.81 0.89,-3.42 2.26,-4.4 -0.44,-0.06 -0.9,-0.1 -1.36,-0.1z") }
    val mouse by lazy { of("mouse", "M13,1.07V9h7c0,-4.08 -3.05,-7.44 -7,-7.93zM4,15c0,4.42 3.58,8 8,8s8,-3.58 8,-8v-4H4v4zM11,1.07C7.05,1.56 4,4.92 4,9h7V1.07z") }
    val paste by lazy { of("paste", "M19,2h-4.18C14.4,0.84 13.3,0 12,0c-1.3,0 -2.4,0.84 -2.82,2H5C3.9,2 3,2.9 3,4v16c0,1.1 0.9,2 2,2h14c1.1,0 2,-0.9 2,-2V4C21,2.9 20.1,2 19,2zM12,2c0.55,0 1,0.45 1,1s-0.45,1 -1,1 -1,-0.45 -1,-1 0.45,-1 1,-1zM19,20H5V4h2v3h10V4h2v16z") }
    val upload by lazy { of("upload", "M9,16h6v-6h4l-7,-7 -7,7h4zM5,18h14v2H5z") }
    val download by lazy { of("download", "M19,9h-4V3H9v6H5l7,7 7,-7zM5,18v2h14v-2H5z") }
    val back by lazy { of("back", "M20,11H7.83l5.59,-5.59L12,4l-8,8 8,8 1.41,-1.41L7.83,13H20v-2z") }
    val search by lazy { of("search", "M15.5,14h-0.79l-0.28,-0.27C15.41,12.59 16,11.11 16,9.5 16,5.91 13.09,3 9.5,3S3,5.91 3,9.5 5.91,16 9.5,16c1.61,0 3.09,-0.59 4.23,-1.57l0.27,0.28v0.79l5,4.99L20.49,19l-4.99,-5zM9.5,14C7.01,14 5,11.99 5,9.5S7.01,5 9.5,5 14,7.01 14,9.5 11.99,14 9.5,14z") }
    val options by lazy { of("options", "M3,17v2h6v-2H3zM3,5v2h10V5H3zM13,21v-2h8v-2h-8v-2h-2v6h2zM7,9v2H3v2h4v2h2V9H7zM21,13v-2H11v2h10zM15,9h2V7h4V5h-4V3h-2v6z") }
    val computer by lazy { of("computer", "M20,18c1.1,0 1.99,-0.9 1.99,-2L22,6c0,-1.1 -0.9,-2 -2,-2H4c-1.1,0 -2,0.9 -2,2v10c0,1.1 0.9,2 2,2H0v2h24v-2h-4zM4,6h16v10H4V6z") }
    val wifi by lazy { of("wifi", "M1,9l2,2c4.97,-4.97 13.03,-4.97 18,0l2,-2C16.93,2.93 7.08,2.93 1,9zM9,17l3,3 3,-3c-1.65,-1.66 -4.34,-1.66 -6,0zM5,13l2,2c2.76,-2.76 7.24,-2.76 10,0l2,-2C15.14,9.14 8.87,9.14 5,13z") }
    val check by lazy { of("check", "M9,16.17L4.83,12l-1.42,1.41L9,19 21,7l-1.41,-1.41z") }
}

val round = RoundedCornerShape(16.dp)

@Composable
fun Card(m: Modifier = Modifier, click: (() -> Unit)? = null, content: @Composable ColumnScope.() -> Unit) {
    Column(m.clip(round).background(MaterialTheme.colorScheme.surfaceContainer).then(if (click != null) Modifier.clickable(onClick = click) else Modifier).padding(16.dp), content = content)
}

@Composable
fun Dim(s: String, m: Modifier = Modifier, lines: Int = 4) = Text(s, m, color = MaterialTheme.colorScheme.onSurfaceVariant, fontSize = 14.sp, lineHeight = 19.sp, maxLines = lines, overflow = TextOverflow.Ellipsis)

@Composable
fun Title(s: String, m: Modifier = Modifier) = Text(s, m, fontSize = 26.sp, fontWeight = FontWeight.SemiBold, color = MaterialTheme.colorScheme.onBackground, maxLines = 1, overflow = TextOverflow.Ellipsis)

/** A line of a list: picture, name, what is known of it, and something at the end. */
@Composable
fun Line(icon: ImageVector, name: String, about: String = "", accent: Boolean = false, click: (() -> Unit)? = null, end: @Composable () -> Unit = {}) {
    Row(Modifier.fillMaxWidth().heightIn(min = 60.dp).clip(RoundedCornerShape(12.dp)).then(if (click != null) Modifier.clickable(onClick = click) else Modifier).padding(horizontal = 12.dp, vertical = 8.dp),
        Arrangement.spacedBy(14.dp), Alignment.CenterVertically) {
        Icon(icon, null, Modifier.size(24.dp), tint = if (accent) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.onSurfaceVariant)
        Column(Modifier.weight(1f)) {
            Text(name, color = MaterialTheme.colorScheme.onSurface, fontSize = 16.sp, maxLines = 2, overflow = TextOverflow.Ellipsis)
            if (about.isNotEmpty()) Dim(about, lines = 3)
        }
        end()
    }
}

@Composable
fun Big(icon: ImageVector, text: String, m: Modifier = Modifier, on: Boolean = false, click: () -> Unit) {
    val c = MaterialTheme.colorScheme
    Column(m.clip(round).background(if (on) c.primary else c.surfaceContainer).clickable(onClick = click).padding(16.dp), Arrangement.spacedBy(10.dp)) {
        Icon(icon, null, Modifier.size(24.dp), tint = if (on) c.onPrimary else c.primary)
        Text(text, color = if (on) c.onPrimary else c.onSurface, fontSize = 15.sp, maxLines = 2)
    }
}

@Composable
fun Middle(text: String) = Box(Modifier.fillMaxWidth().padding(40.dp), Alignment.Center) { Dim(text) }

fun size(n: Long): String = when {
    n < 1024 -> "$n B"
    n < 1 shl 20 -> "%.0f KB".format(n / 1024.0)
    n < 1 shl 30 -> "%.1f MB".format(n / 1048576.0)
    else -> "%.2f GB".format(n / 1073741824.0)
}
