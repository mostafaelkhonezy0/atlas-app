package app.freezer.ui

import android.content.Context
import android.net.Uri
import android.os.Handler
import android.os.Looper
import android.provider.OpenableColumns
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Dialog
import app.freezer.R
import app.freezer.share.FolderKey
import app.freezer.share.FolderView
import app.freezer.share.RemoteFile
import app.freezer.share.ShareClient
import kotlin.concurrent.thread

/// The phone's own name in the folder's list: made once and kept, so the desktop knows which machine wrote a file.
fun deviceId(context: Context): String {
    val kept = Store.device(context)
    if (kept.isNotEmpty()) return kept
    val made = (1..16).map { "0123456789abcdef".random() }.joinToString("")
    Store.setDevice(context, made)
    return made
}

/// The name a picked file carries, from the picker itself.
private fun nameOf(context: Context, uri: Uri): String {
    var name = "file"
    context.contentResolver.query(uri, null, null, null, null)?.use { c ->
        val at = c.getColumnIndex(OpenableColumns.DISPLAY_NAME)
        if (at >= 0 && c.moveToFirst()) name = c.getString(at) ?: name
    }
    return name
}

/// One file's row, the shape Mohamed's own file manager has (2026-01-01): the icon in a round tile, the name in bold, the
/// date and where it came from under it in the muted ink, and the size at the trailing edge - with the desktop's own icons,
/// font and tokens, never the system's.
@Composable
private fun FileRow(file: RemoteFile, onOpen: () -> Unit) {
    Row(
        Modifier.fillMaxWidth().clickable { onOpen() }.padding(horizontal = Atlas.rowX, vertical = 14.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(
            Modifier.size(40.dp).clip(RoundedCornerShape(999.dp)).background(Atlas.hover),
            contentAlignment = Alignment.Center,
        ) {
            AtlasIcon("file.svg", 20.dp)
        }
        Box(Modifier.width(14.dp))
        Column(Modifier.weight(1f)) {
            Line(file.name, Atlas.tBody, Atlas.text, FontWeight.SemiBold)
            Box(Modifier.height(Atlas.gXS))
            Line(
                if (file.device.isEmpty()) when_(file.written)
                else stringResource(R.string.from_device, shortName(file.device), when_(file.written)),
                Atlas.tSmall,
                Atlas.tertiary,
            )
        }
        Box(Modifier.width(Atlas.gLG))
        Line(humanSize(file.size), Atlas.tSmall, Atlas.tertiary)
    }
}

/// The folder's files, the way a phone's file manager shows them: a bar with the way up and the tools, the path under it,
/// and one row per file.
@Composable
fun FilesScreen(onConnect: () -> Unit, onSettings: () -> Unit, onBack: () -> Unit = {}, refreshKey: Int = 0) {
    val context = LocalContext.current
    val main = remember { Handler(Looper.getMainLooper()) }
    var code by remember { mutableStateOf(Store.code(context)) }
    var view by remember { mutableStateOf(FolderView(emptyList(), emptyList(), "")) }
    var busy by remember { mutableStateOf(false) }
    var note by remember { mutableStateOf("") }
    var acting by remember { mutableStateOf<RemoteFile?>(null) }
    var renaming by remember { mutableStateOf<RemoteFile?>(null) }
    var newName by remember { mutableStateOf("") }
    var searching by remember { mutableStateOf(false) }
    var needle by remember { mutableStateOf("") }
    val device = remember { deviceId(context) }
    val server = Store.server(context)
    val cdUpload = stringResource(R.string.cd_upload)
    val cdSearch = stringResource(R.string.cd_search)
    val cdSettings = stringResource(R.string.cd_settings)

    fun refresh() {
        val key = FolderKey.fromCode(code) ?: return
        busy = true
        thread {
            val answer = ShareClient.index(server, key)
            main.post { view = answer; busy = false }
        }
    }

    // the page is composed before the pairing window opens: joining writes the code while this screen is already here, so
    // the parent bumps refreshKey when the window closes and the list reads the folder again
    LaunchedEffect(refreshKey) {
        code = Store.code(context)
        if (code.isNotEmpty()) refresh()
    }

    val pick = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocument()) { uri: Uri? ->
        if (uri == null) return@rememberLauncherForActivityResult
        val key = FolderKey.fromCode(code) ?: return@rememberLauncherForActivityResult
        val name = nameOf(context, uri)
        val bytes = try {
            context.contentResolver.openInputStream(uri)?.use { it.readBytes() }
        } catch (e: Exception) {
            null
        }
        if (bytes == null) {
            note = "err_upload"
            return@rememberLauncherForActivityResult
        }
        busy = true
        note = ""
        thread {
            val ok = ShareClient.upload(server, key, name, bytes, device, System.currentTimeMillis())
            main.post {
                busy = false
                note = if (ok) "" else "err_upload"
                if (ok) refresh()
            }
        }
    }

    Column(Modifier.fillMaxSize().background(Atlas.bg)) {
        // the bar: the way up, then what can be done from here
        Row(
            Modifier.fillMaxWidth().padding(start = Atlas.gSM, end = Atlas.gSM, top = 6.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            val cdBack = stringResource(R.string.cd_back)
            Box(
                Modifier.size(40.dp).clip(RoundedCornerShape(Atlas.rMedium))
                    .semantics { contentDescription = cdBack }
                    .clickable { onBack() },
                contentAlignment = Alignment.Center,
            ) {
                // the way back to the front page, the same chevron the settings page carries
                AtlasIcon("chevron-left.svg", 18.dp, mirrorInRtl = true)
            }
            Box(Modifier.weight(1f))
            if (code.isNotEmpty()) {
                Box(
                    Modifier.size(40.dp).clip(RoundedCornerShape(Atlas.rMedium)).background(Atlas.text)
                        .semantics { contentDescription = cdUpload }
                        .clickable { pick.launch(arrayOf("*/*")) },
                    contentAlignment = Alignment.Center,
                ) {
                    AtlasIcon("plus.svg", 18.dp, Atlas.onAccent)
                }
                Box(Modifier.width(Atlas.gXS))
            }
            Box(
                Modifier.size(40.dp).clip(RoundedCornerShape(Atlas.rMedium))
                    .semantics { contentDescription = cdSearch }
                    .clickable { searching = !searching },
                contentAlignment = Alignment.Center,
            ) {
                AtlasIcon("search.svg", 18.dp)
            }
            Box(Modifier.width(Atlas.gXS))
            Box(
                Modifier.size(40.dp).clip(RoundedCornerShape(Atlas.rMedium))
                    .semantics { contentDescription = cdSettings }
                    .clickable { onSettings() },
                contentAlignment = Alignment.Center,
            ) {
                AtlasIcon("ellipsis.svg", 18.dp)
            }
        }
        // the path, the way the phone's own file manager carries it
        Row(
            Modifier.fillMaxWidth().padding(horizontal = Atlas.rowX, vertical = Atlas.gSM),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            AtlasIcon("folder.svg", 16.dp, tint = null)
            Box(Modifier.width(Atlas.gLG))
            Line(stringResource(R.string.crumb_root), Atlas.tBody, Atlas.text, FontWeight.Medium)
            Box(Modifier.width(Atlas.gXS))
            Line("›", Atlas.tBody, Atlas.tertiary)
            Box(Modifier.width(Atlas.gXS))
            Line(stringResource(R.string.crumb_shared), Atlas.tBody, Atlas.text, FontWeight.Medium)
        }
        if (searching) {
            Box(
                Modifier.fillMaxWidth().padding(horizontal = Atlas.rowX, vertical = Atlas.gSM)
                    .clip(RoundedCornerShape(Atlas.rMedium)).background(Atlas.hover)
                    .border(Atlas.hair, Atlas.border, RoundedCornerShape(Atlas.rMedium))
                    .padding(horizontal = 10.dp, vertical = 9.dp),
            ) {
                if (needle.isEmpty()) Line(stringResource(R.string.search_hint), Atlas.tBody, Atlas.tertiary)
                BasicTextField(
                    value = needle,
                    onValueChange = { needle = it },
                    singleLine = true,
                    textStyle = TextStyle(color = Atlas.text, fontSize = Atlas.tBody, fontFamily = plex()),
                    cursorBrush = SolidColor(Atlas.text),
                    modifier = Modifier.fillMaxWidth(),
                )
            }
        }
        Column(Modifier.fillMaxWidth().weight(1f).verticalScroll(rememberScrollState())) {
            if (code.isEmpty()) {
                Box(Modifier.padding(horizontal = Atlas.rowX, vertical = Atlas.gLG)) {
                    Action(stringResource(R.string.action_connect), true) { onConnect() }
                }
            } else if (busy && view.files.isEmpty()) {
                Box(Modifier.padding(horizontal = Atlas.rowX, vertical = Atlas.gLG)) {
                    Line(stringResource(R.string.status_checking), Atlas.tSmall, Atlas.tertiary)
                }
            } else if (view.error.isNotEmpty()) {
                Box(Modifier.padding(horizontal = Atlas.rowX, vertical = Atlas.gLG)) {
                    Line(stringResource(R.string.err_server), Atlas.tSmall, Atlas.danger)
                }
            } else if (view.files.isEmpty()) {
                Box(Modifier.padding(horizontal = Atlas.rowX, vertical = Atlas.gLG)) {
                    Line(stringResource(R.string.files_none), Atlas.tSmall, Atlas.tertiary)
                }
            }
            if (note.isNotEmpty()) {
                Box(Modifier.padding(horizontal = Atlas.rowX, vertical = Atlas.gSM)) {
                    Line(stringResource(R.string.err_upload), Atlas.tSmall, Atlas.danger)
                }
            }
            val shown = if (needle.isEmpty()) view.files else view.files.filter { it.name.contains(needle, ignoreCase = true) }
            shown.forEach { f ->
                FileRow(f) { acting = f }
                Box(
                    Modifier.fillMaxWidth().padding(start = 70.dp).height(Atlas.hair).background(Atlas.hover),
                )
            }
        }
    }

    acting?.let { file ->
        Dialog(onDismissRequest = { acting = null }) {
            Column(
                Modifier.fillMaxWidth().clip(RoundedCornerShape(Atlas.rSection)).background(Atlas.surface)
                    .padding(Atlas.padSection),
                verticalArrangement = Arrangement.spacedBy(Atlas.gLG),
            ) {
                Line(file.name, Atlas.tBody, Atlas.text, FontWeight.Medium)
                Line(stringResource(R.string.actions_hint), Atlas.tSmall, Atlas.tertiary)
                Action(stringResource(R.string.action_copy), false) {
                    acting = null
                    renaming = file
                    newName = copyName(file.name)
                }
                Action(stringResource(R.string.action_rename), false) {
                    acting = null
                    renaming = file
                    newName = file.name
                }
                Action(stringResource(R.string.action_delete), false) {
                    acting = null
                    val key = FolderKey.fromCode(code) ?: return@Action
                    busy = true
                    thread {
                        val ok = ShareClient.delete(server, key, file.id)
                        main.post { busy = false; if (ok) refresh() }
                    }
                }
                Action(stringResource(R.string.action_cancel), false) { acting = null }
            }
        }
    }

    renaming?.let { file ->
        Dialog(onDismissRequest = { renaming = null }) {
            Column(
                Modifier.fillMaxWidth().clip(RoundedCornerShape(Atlas.rSection)).background(Atlas.surface)
                    .padding(Atlas.padSection),
                verticalArrangement = Arrangement.spacedBy(Atlas.gLG),
            ) {
                Line(stringResource(R.string.new_name), Atlas.tBody, Atlas.text, FontWeight.Medium)
                Box(
                    Modifier.fillMaxWidth().clip(RoundedCornerShape(Atlas.rMedium)).background(Atlas.hover)
                        .border(Atlas.hair, Atlas.border, RoundedCornerShape(Atlas.rMedium))
                        .padding(horizontal = 10.dp, vertical = 9.dp),
                ) {
                    BasicTextField(
                        value = newName,
                        onValueChange = { newName = it },
                        singleLine = true,
                        textStyle = TextStyle(color = Atlas.text, fontSize = Atlas.tBody, fontFamily = plex()),
                        cursorBrush = SolidColor(Atlas.text),
                        modifier = Modifier.fillMaxWidth(),
                    )
                }
                Action(stringResource(R.string.action_save), true) {
                    val key = FolderKey.fromCode(code) ?: return@Action
                    val to = newName.trim()
                    renaming = null
                    if (to.isEmpty() || to == file.name) return@Action
                    busy = true
                    thread {
                        val ok = ShareClient.rename(server, key, file, to, device, System.currentTimeMillis())
                        main.post { busy = false; if (ok) refresh() }
                    }
                }
                Action(stringResource(R.string.action_cancel), false) { renaming = null }
            }
        }
    }
}

/// "holiday.jpg" → "holiday copy.jpg": the copy keeps the extension the phone's own file manager would keep.
fun copyName(name: String): String {
    val dot = name.lastIndexOf('.')
    return if (dot <= 0) "$name copy" else name.substring(0, dot) + " copy" + name.substring(dot)
}
