package dev.serene.phone

import android.content.Context
import android.content.Intent
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.asPaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.core.graphics.drawable.toBitmap
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

/** The apps whose notifications stay on this phone. */
object Muted {
    private const val KEY = "stays-here"
    private const val SEEN = "has-said-something"

    fun all(c: Context): Set<String> = App.prefs(c).getStringSet(KEY, null).orEmpty()
    fun set(c: Context, app: String, muted: Boolean) = App.prefs(c).edit().putStringSet(KEY, if (muted) all(c) + app else all(c) - app).apply()

    /** Those that ever showed something come first in the list. */
    fun seen(c: Context): Set<String> = App.prefs(c).getStringSet(SEEN, null).orEmpty()
    fun saw(c: Context, app: String) { val s = seen(c); if (app !in s) App.prefs(c).edit().putStringSet(SEEN, s + app).apply() }

    class One(val app: String, val name: String)

    /** Every app one can open and every one that said something, by name. */
    fun list(c: Context): List<One> {
        val p = c.packageManager
        val seen = seen(c)
        val open = p.queryIntentActivities(Intent(Intent.ACTION_MAIN).addCategory(Intent.CATEGORY_LAUNCHER), 0).map { it.activityInfo.packageName }
        return (open + seen).distinct().filter { it != c.packageName }
            .mapNotNull { try { One(it, p.getApplicationLabel(p.getApplicationInfo(it, 0)).toString()) } catch (_: android.content.pm.PackageManager.NameNotFoundException) { null } }
            .sortedWith(compareBy<One> { it.app !in seen }.thenBy(String.CASE_INSENSITIVE_ORDER) { it.name })
    }
}

@Composable
fun MutedScreen(back: () -> Unit) = Over("On your PC, too", back) {
    val c = LocalContext.current
    var muted by remember { mutableStateOf(Muted.all(c)) }
    val apps by produceState<List<Muted.One>?>(null) { value = withContext(Dispatchers.IO) { Muted.list(c) } }
    Dim("Off: what this app says stays on your phone, its calls too.", Modifier.padding(start = 24.dp, end = 24.dp, bottom = 12.dp))
    LazyColumn(Modifier.fillMaxSize().padding(horizontal = 16.dp).clip(RoundedCornerShape(topStart = 24.dp, topEnd = 24.dp)).background(MaterialTheme.colorScheme.surfaceContainer), contentPadding = WindowInsets.navigationBars.asPaddingValues()) {
        items(apps.orEmpty(), key = { it.app }) { a ->
            val picture by produceState<androidx.compose.ui.graphics.ImageBitmap?>(null, a.app) {
                value = withContext(Dispatchers.IO) { try { c.packageManager.getApplicationIcon(a.app).toBitmap(96, 96).asImageBitmap() } catch (_: Exception) { null } }
            }
            val turn = { on: Boolean -> Muted.set(c, a.app, !on); muted = Muted.all(c) }
            Row(Modifier.fillMaxWidth().clickable { turn(a.app in muted) }.padding(horizontal = 16.dp, vertical = 10.dp), Arrangement.spacedBy(14.dp), Alignment.CenterVertically) {
                Box(Modifier.size(36.dp)) { picture?.let { Image(it, null, Modifier.fillMaxSize()) } }
                Text(a.name, Modifier.weight(1f), color = MaterialTheme.colorScheme.onSurface, fontSize = 16.sp, maxLines = 1, overflow = TextOverflow.Ellipsis)
                Switch(a.app !in muted, turn)
            }
        }
    }
}
