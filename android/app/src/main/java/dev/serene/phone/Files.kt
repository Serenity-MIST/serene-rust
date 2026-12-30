package dev.serene.phone

import android.os.Environment
import android.os.Handler
import android.os.Looper
import androidx.activity.compose.BackHandler
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.dp
import java.io.File
import java.text.DateFormat
import java.util.Date
import java.util.concurrent.Executors

private val main = Handler(Looper.getMainLooper())
/** Two files at a time: more only take the Wi-Fi from each other. */
private val copies = Executors.newFixedThreadPool(2)

/** Copies a file of the computer into Download/Serene and shows it, if it is the only one asked for. */
fun fetch(c: android.content.Context, i: Computer.Item, open: Boolean) {
    val x = Copy(i.name, false)
    Now.copies.add(0, x)
    val app = c.applicationContext
    copies.execute {
        try {
            val f = Computer.fetch(app, i, File(Environment.getExternalStoragePublicDirectory(Environment.DIRECTORY_DOWNLOADS), "Serene")) { at, of -> main.post { x.share = at.toFloat() / of.coerceAtLeast(1) } }
            android.media.MediaScannerConnection.scanFile(app, arrayOf(f.path), null, null)
            main.post { x.file = f; x.done = true; if (open) show(c, f) else say(app, "${i.name} is here") }
        } catch (e: Exception) { App.log("fetch ${i.name}: $e"); main.post { x.failed = true; say(app, "${i.name} broke off") } }
    }
}

/** The computer's folders. */
@Composable
fun Files(leave: () -> Unit) {
    val c = LocalContext.current
    val way = remember { mutableStateListOf<Computer.Item>() } // the folders opened, one in the other
    var all by remember { mutableStateOf<List<Computer.Item>?>(null) }
    var wrong by remember { mutableStateOf("") }
    var words by remember { mutableStateOf<String?>(null) }
    var again by remember { mutableStateOf(0) }
    val here = way.lastOrNull()
    val upload = rememberLauncherForActivityResult(ActivityResultContracts.OpenMultipleDocuments()) { if (it.isNotEmpty() && here != null) { Send.files(c, it, here.path); main.postDelayed({ again++ }, 3000) } }

    LaunchedEffect(here?.path, words, again, Now.online) {
        val w = words
        if (w != null) kotlinx.coroutines.delay(350) // while one types
        all = null
        wrong = ""
        if (w != null && w.trim().length < 2) { all = listOf(); return@LaunchedEffect }
        try { all = kotlinx.coroutines.withContext(kotlinx.coroutines.Dispatchers.IO) { if (w != null) Computer.search(c, w.trim()) else if (here == null) Computer.places(c) else Computer.list(c, here.path) } }
        catch (e: Refused) { wrong = "The PC does not let this folder be opened." }
        catch (e: java.io.IOException) { wrong = "The PC is not reachable right now. Is it on, and are both in your Wi-Fi?" }
    }
    BackHandler { if (words != null) words = null else if (way.isNotEmpty()) way.removeAt(way.lastIndex) else leave() }

    Column(Modifier.fillMaxSize()) {
        Row(Modifier.fillMaxWidth().padding(start = 8.dp, end = 8.dp, top = 4.dp), Arrangement.spacedBy(4.dp), Alignment.CenterVertically) {
            if (here != null || words != null) IconButton({ if (words != null) words = null else way.removeAt(way.lastIndex) }) { Icon(Icons.back, "Back") }
            val w = words
            if (w != null) OutlinedTextField(w, { words = it }, Modifier.weight(1f), singleLine = true, placeholder = { Text("Search the PC") })
            else {
                Title(here?.name ?: Now.paired?.name ?: "PC", Modifier.weight(1f).padding(start = 8.dp))
                IconButton({ words = "" }) { Icon(Icons.search, "Search") }
                if (here != null) IconButton({ upload.launch(arrayOf("*/*")) }) { Icon(Icons.upload, "Put files here") }
            }
        }
        val list = all
        when {
            wrong.isNotEmpty() -> Column(Modifier.fillMaxWidth(), horizontalAlignment = Alignment.CenterHorizontally) { Middle(wrong); TextButton({ again++ }) { Text("Try again") } }
            list == null -> Box(Modifier.fillMaxWidth().padding(40.dp), Alignment.Center) { CircularProgressIndicator(Modifier.size(28.dp)) }
            list.isEmpty() -> Middle(if (words != null) (if ((words ?: "").length < 2) "Type a part of the name" else "Nothing found") else "This folder is empty")
            else -> LazyColumn(Modifier.fillMaxSize().padding(horizontal = 8.dp)) {
                items(list, { it.path }) { i ->
                    val day = if (i.at > 0) DateFormat.getDateInstance(DateFormat.MEDIUM).format(Date(i.at * 1000)) else ""
                    val about = if (words != null) i.path.dropLast(i.name.length).trimEnd('\\', '/') else if (i.folder) day else listOf(size(i.size), day).filter { it.isNotEmpty() }.joinToString("  ·  ")
                    Line(if (i.folder) Icons.folder else if (i.name.substringAfterLast('.').lowercase() in pictures) Icons.image else Icons.file, i.name, about, i.folder,
                        { if (i.folder) { words = null; way.add(i) } else fetch(c, i, true) }) {
                        if (!i.folder) IconButton({ fetch(c, i, false); say(c, "Copying ${i.name}") }) { Icon(Icons.download, "Copy to this phone", Modifier.size(20.dp)) }
                    }
                }
            }
        }
    }
}

private val pictures = setOf("jpg", "jpeg", "png", "gif", "webp", "heic", "bmp", "avif")
