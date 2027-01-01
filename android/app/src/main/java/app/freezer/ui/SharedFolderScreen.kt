package app.freezer.ui

import android.os.Handler
import android.os.Looper
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.activity.compose.rememberLauncherForActivityResult
import com.journeyapps.barcodescanner.ScanContract
import com.journeyapps.barcodescanner.ScanOptions
import app.freezer.R
import org.json.JSONObject
import java.net.HttpURLConnection
import java.net.URL
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale
import kotlin.concurrent.thread

/// The server the desktop talks to when the person has not named one: crates/rf-app/src/share_folder.rs, DEFAULT_SERVER.
private const val SERVER = "https://freezer-share.elkhonizy6.workers.dev"

/// One file as the server's index has it: the id is a keyed hash of the path, so the phone knows how big it is and which machine
/// wrote it, never its name - the name is sealed and only a device with the key can read it.
data class ShareRow(val id: String, val size: Long, val written: Long, val device: String)

/// One machine that has written to the folder.
data class ShareDevice(val id: String, val files: Int, val written: Long)

/// What the server answered for a folder.
data class ShareIndex(val rows: List<ShareRow>, val devices: List<ShareDevice>, val error: String)

/// Reads the folder's index: the phone's own half of the shared folder, on the same server the desktop uses.
fun readIndex(code: String): ShareIndex {
    val folder = code.trim().lowercase()
    if (folder.length != 64) return ShareIndex(emptyList(), emptyList(), "err_code_length")
    return try {
        val url = URL("$SERVER/f/$folder/index")
        val conn = (url.openConnection() as HttpURLConnection).apply {
            requestMethod = "GET"
            connectTimeout = 8000
            readTimeout = 8000
        }
        val body = conn.inputStream.bufferedReader().use { it.readText() }
        val entries = JSONObject(body).getJSONArray("entries")
        val rows = ArrayList<ShareRow>()
        val devices = LinkedHashMap<String, ShareDevice>()
        for (i in 0 until entries.length()) {
            val e = entries.getJSONObject(i)
            val row = ShareRow(
                e.optString("id"),
                e.optLong("size"),
                e.optLong("written"),
                e.optString("device"),
            )
            rows.add(row)
            val seen = devices[row.device]
            devices[row.device] = if (seen == null) {
                ShareDevice(row.device, 1, row.written)
            } else {
                ShareDevice(row.device, seen.files + 1, maxOf(seen.written, row.written))
            }
        }
        ShareIndex(rows.sortedByDescending { it.written }, devices.values.sortedByDescending { it.written }, "")
    } catch (e: Exception) {
        ShareIndex(emptyList(), emptyList(), "err_server")
    }
}


/// The two errors the server read can produce, as resources: the page never writes a sentence of its own.
fun errorId(key: String): Int = when (key) {
    "err_code_length" -> R.string.err_code_length
    else -> R.string.err_server
}

/// A machine's own name, short: the desktop writes the computer's name, so a phone shows as its own id.
fun shortName(id: String): String = if (id.length <= 12) id else id.take(10) + "…"

/// A size the way the desktop writes one ("24.7 GB"): the same wording the file manager uses.
fun humanSize(bytes: Long): String {
    if (bytes <= 0L) return "0 B"
    val units = arrayOf("B", "KB", "MB", "GB", "TB")
    var v = bytes.toDouble()
    var i = 0
    while (v >= 1024.0 && i < units.size - 1) {
        v /= 1024.0
        i++
    }
    return if (i == 0) "${v.toLong()} ${units[i]}" else String.format(Locale.US, "%.1f %s", v, units[i])
}

fun when_(ms: Long): String =
    if (ms <= 0L) "" else SimpleDateFormat("d MMM HH:mm", Locale.getDefault()).format(Date(ms))

@Composable
private fun Line(text: String, size: androidx.compose.ui.unit.TextUnit, colour: Color, weight: FontWeight = FontWeight.Normal, maxLines: Int = 1) {
    BasicText(
        text = text,
        style = TextStyle(color = colour, fontSize = size, fontFamily = plex(), fontWeight = weight),
        maxLines = maxLines,
        overflow = TextOverflow.Ellipsis,
    )
}

/// A section: the surface at radius 18 with 16 px of padding, a title above its rows - the desktop's own section.
@Composable
private fun Block(title: String, content: @Composable () -> Unit) {
    Column(
        Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(Atlas.rSection))
            .background(Atlas.surface)
            .padding(Atlas.padSection),
    ) {
        Line(title, Atlas.tSmall, Atlas.tertiary, FontWeight.Medium)
        Box(Modifier.height(Atlas.gXXL))
        content()
    }
}

/// The switch the desktop's page has, in the phone's shape: a track with the knob at its end.
@Composable
private fun Switch(on: Boolean, onChange: (Boolean) -> Unit) {
    Box(
        Modifier
            .width(44.dp)
            .height(24.dp)
            .clip(RoundedCornerShape(999.dp))
            .background(if (on) Atlas.text else Atlas.pressed)
            .clickable { onChange(!on) }
            .padding(2.dp),
        contentAlignment = if (on) Alignment.CenterEnd else Alignment.CenterStart,
    ) {
        Box(
            Modifier
                .size(20.dp)
                .clip(RoundedCornerShape(999.dp))
                .background(if (on) Atlas.onAccent else Atlas.tertiary),
        )
    }
}

/// A row that acts: the desktop's flat button, the theme's ink on the dark ground.
@Composable
private fun Action(text: String, primary: Boolean, onClick: () -> Unit) {
    Box(
        Modifier
            .clip(RoundedCornerShape(Atlas.rMedium))
            .background(if (primary) Atlas.text else Atlas.hover)
            .border(Atlas.hair, if (primary) Atlas.text else Atlas.border, RoundedCornerShape(Atlas.rMedium))
            .clickable { onClick() }
            .padding(horizontal = 14.dp, vertical = 8.dp),
    ) {
        Line(text, Atlas.tBody, if (primary) Atlas.onAccent else Atlas.text, FontWeight.Medium)
    }
}

/// The code inside the picture the desktop shows ("freezer://pair?c=<code>&s=<server>&d=<device>"), or the bare code if
/// someone printed just that. Empty when the picture holds no code: the page then keeps the code it had.
fun codeFromScan(text: String): String {
    val param = Regex("[?&]c=([0-9a-fA-F]{8,64})").find(text)
    if (param != null) return param.groupValues[1].lowercase()
    val bare = Regex("[0-9a-fA-F]{64}").find(text)
    return bare?.value?.lowercase() ?: ""
}

/// The shared folder on the phone: the desktop's page (Files > Shared folder) in the phone's shape - the folder's code, the
/// switch, the machines the server has seen, and the files in it.
@Composable
fun SharedFolderScreen(showTitle: Boolean = true) {
    var code by remember { mutableStateOf("") }
    var joined by remember { mutableStateOf(false) }
    var on by remember { mutableStateOf(true) }
    var index by remember { mutableStateOf(ShareIndex(emptyList(), emptyList(), "")) }
    var busy by remember { mutableStateOf(false) }
    val main = remember { Handler(Looper.getMainLooper()) }

    fun reload(with: String) {
        busy = true
        thread {
            val answer = readIndex(with)
            main.post {
                index = answer
                busy = false
            }
        }
    }

    // the camera reads the picture on the desktop page: the code goes in by itself, no typing
    val scanContext = LocalContext.current
    val scanPrompt = stringResource(R.string.scan_prompt)
    val scan = rememberLauncherForActivityResult(ScanContract()) { result ->
        val found = result.contents?.let { codeFromScan(it) } ?: ""
        if (found.isNotEmpty()) {
            code = found
            joined = true
            Store.setCode(scanContext, found)
            reload(found)
        }
    }

    Column(
        Modifier
            .fillMaxSize()
            .background(Atlas.bg)
            .systemBarsPadding(),
    ) {
        // the page's name, the way the desktop's page names itself
        if (showTitle) {
            Row(
                Modifier.fillMaxWidth().padding(start = Atlas.rowX, end = Atlas.rowX, top = 18.dp, bottom = Atlas.gSM),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Column(Modifier.fillMaxWidth()) {
                    Line(stringResource(R.string.shared_title), Atlas.tTitle, Atlas.text, FontWeight.Bold)
                    Box(Modifier.height(Atlas.gXS))
                    Line(stringResource(R.string.shared_subtitle), Atlas.tSmall, Atlas.tertiary)
                }
            }
        } else {
            Box(Modifier.height(Atlas.gLG))
        }
        Column(
            Modifier.fillMaxWidth().weight(1f).verticalScroll(rememberScrollState())
                .padding(horizontal = Atlas.rowX, vertical = Atlas.gLG),
            verticalArrangement = Arrangement.spacedBy(Atlas.gXXL),
        ) {
            Block(stringResource(R.string.block_code)) {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Box(
                        Modifier
                            .weight(1f)
                            .clip(RoundedCornerShape(Atlas.rMedium))
                            .background(Atlas.hover)
                            .border(Atlas.hair, Atlas.border, RoundedCornerShape(Atlas.rMedium))
                            .padding(horizontal = 10.dp, vertical = 9.dp),
                    ) {
                        if (code.isEmpty()) {
                            Line(stringResource(R.string.code_hint), Atlas.tBody, Atlas.tertiary)
                        }
                        BasicTextField(
                            value = code,
                            onValueChange = { code = it.trim().take(64) },
                            singleLine = true,
                            textStyle = TextStyle(color = Atlas.text, fontSize = Atlas.tBody, fontFamily = plex()),
                            cursorBrush = SolidColor(Atlas.text),
                            modifier = Modifier.fillMaxWidth(),
                        )
                    }
                    Box(Modifier.width(Atlas.gLG))
                    val context = LocalContext.current
                    Action(stringResource(if (joined) R.string.action_refresh else R.string.action_join), true) {
                        joined = true
                        Store.setCode(context, code)
                        reload(code)
                    }
                }
                Box(Modifier.height(Atlas.gSM))
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Action(stringResource(R.string.action_scan), false) {
                        scan.launch(
                            ScanOptions()
                                .setDesiredBarcodeFormats(ScanOptions.QR_CODE)
                                .setPrompt(scanPrompt)
                                .setBeepEnabled(false)
                                .setOrientationLocked(false),
                        )
                    }
                    Box(Modifier.width(Atlas.gLG))
                    Line(stringResource(R.string.scan_hint), Atlas.tSmall, Atlas.tertiary, maxLines = 2)
                }
                Box(Modifier.height(Atlas.gLG))
                Line(
                    if (busy) stringResource(R.string.status_checking)
                    else if (index.error.isNotEmpty()) stringResource(errorId(index.error))
                    else if (joined) stringResource(R.string.status_joined, index.rows.size, index.devices.size)
                    else stringResource(R.string.status_hint),
                    Atlas.tSmall,
                    if (index.error.isNotEmpty()) Atlas.danger else Atlas.tertiary,
                )
            }
            Block(stringResource(R.string.block_sync)) {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Column(Modifier.weight(1f)) {
                        Line(stringResource(R.string.block_sync), Atlas.tBody, Atlas.text, FontWeight.Medium)
                        Box(Modifier.height(Atlas.gXS))
                        Line(
                            if (on) stringResource(R.string.sync_on) else stringResource(R.string.sync_off),
                            Atlas.tSmall,
                            Atlas.tertiary,
                        )
                    }
                    Switch(on) { on = it }
                }
            }
            if (joined && index.devices.isNotEmpty()) {
                Block(stringResource(R.string.block_devices)) {
                    Column(verticalArrangement = Arrangement.spacedBy(Atlas.gLG)) {
                        index.devices.forEach { d ->
                            Row(verticalAlignment = Alignment.CenterVertically) {
                                Box(Modifier.size(6.dp).clip(RoundedCornerShape(999.dp)).background(Atlas.text))
                                Box(Modifier.width(Atlas.gLG))
                                Column(Modifier.weight(1f)) {
                                    Line(shortName(d.id), Atlas.tBody, Atlas.text, FontWeight.Medium)
                                    Box(Modifier.height(Atlas.gXS))
                                    Line(stringResource(R.string.device_row, d.files, when_(d.written)), Atlas.tSmall, Atlas.tertiary)
                                }
                            }
                        }
                    }
                }
            }
            if (joined) {
                Block(stringResource(R.string.block_files)) {
                    if (index.rows.isEmpty()) {
                        Line(stringResource(R.string.files_empty), Atlas.tSmall, Atlas.tertiary)
                    } else {
                        Column(verticalArrangement = Arrangement.spacedBy(Atlas.gLG)) {
                            index.rows.take(30).forEach { f ->
                                Row(verticalAlignment = Alignment.CenterVertically) {
                                    Column(Modifier.weight(1f)) {
                                        Line(shortName(f.id), Atlas.tBody, Atlas.text, FontWeight.Medium)
                                        Box(Modifier.height(Atlas.gXS))
                                        Line(stringResource(R.string.file_row, humanSize(f.size), when_(f.written), shortName(f.device)), Atlas.tSmall, Atlas.tertiary)
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        // the phone's own part: a file from here into the folder
        Row(
            Modifier.fillMaxWidth().padding(horizontal = Atlas.rowX, vertical = Atlas.gLG),
            horizontalArrangement = Arrangement.End,
        ) {
            Action(stringResource(R.string.action_share_file), true) { }
        }
    }
}
