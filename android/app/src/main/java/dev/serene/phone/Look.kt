package dev.serene.phone

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.Typography
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.em
import androidx.compose.ui.unit.sp

/** The computer's look: its accent, light or dark as it is there. The grounds have a breath of the accent, so that they belong to it. */
@Composable
fun Look(content: @Composable () -> Unit) {
    val accent = try { Color(android.graphics.Color.parseColor(Now.state.optString("accent", "#4cc2ff"))) } catch (_: IllegalArgumentException) { Color(0xFF4CC2FF) }
    val on = if (accent.luminance() > 0.4f) Color(0xFF101010) else Color.White
    val light = Now.state.optBoolean("light")
    fun ground(c: Long, much: Float) = lerp(Color(c), accent, much)
    val colors = if (light) lightColorScheme(primary = accent, onPrimary = on, secondaryContainer = accent.copy(alpha = .16f), background = ground(0xFFF3F4F7, .03f), surface = ground(0xFFF3F4F7, .03f),
            surfaceContainer = Color.White, surfaceContainerHigh = ground(0xFFEBEDF1, .06f), surfaceContainerHighest = ground(0xFFE1E4EA, .08f), onBackground = Color(0xFF16181C), onSurface = Color(0xFF16181C), onSurfaceVariant = Color(0xFF5C6069), outlineVariant = Color(0x14000000))
        else darkColorScheme(primary = accent, onPrimary = on, secondaryContainer = accent.copy(alpha = .20f), background = ground(0xFF101114, .025f), surface = ground(0xFF101114, .025f),
            surfaceContainer = ground(0xFF1A1C20, .035f), surfaceContainerHigh = ground(0xFF25282E, .05f), surfaceContainerHighest = ground(0xFF30343B, .06f), onBackground = Color(0xFFF1F2F4), onSurface = Color(0xFFF1F2F4), onSurfaceVariant = Color(0xFF9DA2AC), outlineVariant = Color(0x14FFFFFF))
    MaterialTheme(colorScheme = colors, typography = Typography(bodyLarge = TextStyle(fontSize = 16.sp, lineHeight = 22.sp), labelLarge = TextStyle(fontSize = 15.sp, fontWeight = FontWeight.SemiBold)), content = content)
}

/** The colours a thing has wherever it shows, on light and dark. */
object Hue {
    val blue = Color(0xFF3D8BFF); val green = Color(0xFF2FB765); val orange = Color(0xFFF08A24); val pink = Color(0xFFE9508A)
    val purple = Color(0xFF9163F2); val red = Color(0xFFE5484D); val teal = Color(0xFF1FA7B8); val yellow = Color(0xFFE2A411); val grey = Color(0xFF7C828D)
}

val round = RoundedCornerShape(24.dp)

@Composable
fun Card(m: Modifier = Modifier, click: (() -> Unit)? = null, content: @Composable ColumnScope.() -> Unit) {
    Column(m.clip(round).background(MaterialTheme.colorScheme.surfaceContainer).then(if (click != null) Modifier.clickable(onClick = click) else Modifier).padding(16.dp), content = content)
}

/** Lines that belong together, on one ground, with what they are about above. */
@Composable
fun Group(title: String = "", content: @Composable ColumnScope.() -> Unit) = Column(Modifier.fillMaxWidth(), Arrangement.spacedBy(8.dp)) {
    if (title.isNotEmpty()) Text(title, Modifier.padding(start = 16.dp, top = 8.dp), color = MaterialTheme.colorScheme.onSurfaceVariant, fontSize = 13.sp, fontWeight = FontWeight.SemiBold)
    Column(Modifier.fillMaxWidth().clip(round).background(MaterialTheme.colorScheme.surfaceContainer).padding(vertical = 4.dp), content = content)
}

@Composable
fun Dim(s: String, m: Modifier = Modifier, lines: Int = 4) = Text(s, m, color = MaterialTheme.colorScheme.onSurfaceVariant, fontSize = 13.5.sp, lineHeight = 18.sp, maxLines = lines, overflow = TextOverflow.Ellipsis)

@Composable
fun Title(s: String, m: Modifier = Modifier) = Text(s, m, fontSize = 28.sp, lineHeight = 34.sp, letterSpacing = (-0.02).em, fontWeight = FontWeight.Bold, color = MaterialTheme.colorScheme.onBackground, maxLines = 1, overflow = TextOverflow.Ellipsis)

/** A picture on a square of its colour. */
@Composable
fun Badge(icon: ImageVector, hue: Color, size: Int = 40) = Box(Modifier.size(size.dp).clip(RoundedCornerShape((size * .3f).dp)).background(hue.copy(alpha = .16f)), Alignment.Center) {
    Icon(icon, null, Modifier.size((size * .55f).dp), tint = hue)
}

/** A line of a list: picture, name, what is known of it, and something at the end. */
@Composable
fun Line(icon: ImageVector, name: String, about: String = "", hue: Color = Hue.grey, click: (() -> Unit)? = null, end: @Composable () -> Unit = {}) {
    Row(Modifier.fillMaxWidth().heightIn(min = 64.dp).then(if (click != null) Modifier.clickable(onClick = click) else Modifier).padding(horizontal = 16.dp, vertical = 10.dp),
        Arrangement.spacedBy(14.dp), Alignment.CenterVertically) {
        Badge(icon, hue)
        Column(Modifier.weight(1f)) {
            Text(name, color = MaterialTheme.colorScheme.onSurface, fontSize = 16.sp, lineHeight = 21.sp, fontWeight = FontWeight.Medium, maxLines = 2, overflow = TextOverflow.Ellipsis)
            if (about.isNotEmpty()) Dim(about, lines = 3)
        }
        end()
    }
}

/** What stands at the end of a line that is set up, and of one that opens something. */
@Composable
fun Done() = Icon(Icons.check, null, Modifier.size(22.dp), tint = MaterialTheme.colorScheme.primary)
@Composable
fun Opens() = Icon(Icons.more, null, Modifier.size(22.dp), tint = MaterialTheme.colorScheme.onSurfaceVariant.copy(alpha = .6f))

/** A round button with its name below. */
@Composable
fun Quick(icon: ImageVector, name: String, m: Modifier = Modifier, main: Boolean = false, click: () -> Unit) {
    val c = MaterialTheme.colorScheme
    Column(m.clip(round).clickable(onClick = click).padding(vertical = 6.dp), Arrangement.spacedBy(8.dp), Alignment.CenterHorizontally) {
        Box(Modifier.size(60.dp).clip(CircleShape).background(if (main) c.primary else c.surfaceContainerHigh), Alignment.Center) { Icon(icon, null, Modifier.size(26.dp), tint = if (main) c.onPrimary else c.onSurface) }
        Text(name, color = c.onSurface, fontSize = 13.sp, fontWeight = FontWeight.Medium, textAlign = TextAlign.Center, maxLines = 1)
    }
}

/** A field to write in. `send` is what the keyboard's own button does. */
@Composable
fun Pill(text: String, now: (String) -> Unit, hint: String, m: Modifier = Modifier, icon: ImageVector? = null, send: (() -> Unit)? = null, end: @Composable () -> Unit = {}) {
    val c = MaterialTheme.colorScheme
    BasicTextField(text, now, m.fillMaxWidth(), singleLine = true, textStyle = TextStyle(color = c.onSurface, fontSize = 16.sp), cursorBrush = SolidColor(c.primary),
        keyboardOptions = KeyboardOptions(imeAction = if (send != null) ImeAction.Send else ImeAction.Search), keyboardActions = if (send != null) KeyboardActions(onSend = { send() }) else KeyboardActions()) { field ->
        Row(Modifier.height(52.dp).clip(CircleShape).background(c.surfaceContainerHigh).padding(start = 18.dp, end = 6.dp), Arrangement.spacedBy(10.dp), Alignment.CenterVertically) {
            if (icon != null) Icon(icon, null, Modifier.size(20.dp), tint = c.onSurfaceVariant)
            Box(Modifier.weight(1f)) { if (text.isEmpty()) Text(hint, color = c.onSurfaceVariant, fontSize = 16.sp, maxLines = 1); field() }
            Row { end() }
        }
    }
}

/** Said when there is nothing to show. */
@Composable
fun Middle(icon: ImageVector, text: String, after: @Composable () -> Unit = {}) = Column(Modifier.fillMaxWidth().padding(horizontal = 40.dp, vertical = 72.dp), Arrangement.spacedBy(16.dp), Alignment.CenterHorizontally) {
    Badge(icon, MaterialTheme.colorScheme.primary, 72)
    Text(text, color = MaterialTheme.colorScheme.onSurfaceVariant, fontSize = 15.sp, lineHeight = 21.sp, textAlign = TextAlign.Center)
    after()
}

fun size(n: Long): String = when {
    n < 1024 -> "$n B"
    n < 1 shl 20 -> "%.0f KB".format(n / 1024.0)
    n < 1 shl 30 -> "%.1f MB".format(n / 1048576.0)
    else -> "%.2f GB".format(n / 1073741824.0)
}
