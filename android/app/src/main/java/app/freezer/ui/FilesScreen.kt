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

/// The folder's files, the way a phone's file manager shows them: the name, what it is, and the way to act on it.
@Composable
fun FilesScreen(onConnect: () -> Unit) {
    val context = LocalContext.current
    val main = remember { Handler(Looper.getMainLooper()) }
    var code by remember { mutableStateOf(Store.code(context)) }
    var view by remember { mutableStateOf(FolderView(emptyList(), emptyList(), "")) }
    var busy by remember { mutableStateOf(false) }
    var note by remember { mutableStateOf("") }
    var acting by remember { mutableStateOf<RemoteFile?>(null) }
    var renaming by remember { mutableStateOf<RemoteFile?>(null) }
    var newName by remember { mutableStateOf("") }
    val device = remember { deviceId(context) }
    val server = Store.server(context)

    fun refresh() {
        val key = FolderKey.fromCode(code) ?: return
        busy = true
        thread {
            val answer = ShareClient.index(server, key)
            main.post { view = answer; busy = false }
        }
    }

    // the app opens on this page: a folder already paired is read at once
    LaunchedEffect(Unit) {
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
        Row(
            Modifier.fillMaxWidth().padding(start = Atlas.rowX, end = Atlas.rowX, top = 18.dp, bottom = Atlas.gSM),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Column(Modifier.weight(1f)) {
                Line(stringResource(R.string.files_title), Atlas.tTitle, Atlas.text, FontWeight.Bold)
                Box(Modifier.height(Atlas.gXS))
                Line(
                    if (code.isEmpty()) stringResource(R.string.files_not_paired)
                    else if (view.devices.isEmpty()) stringResource(R.string.shared_subtitle)
                    else stringResource(R.string.status_joined, view.files.size, view.devices.size),
                    Atlas.tSmall,
                    Atlas.tertiary,
                )
            }
            if (code.isNotEmpty()) {
                Box(
                    Modifier.size(40.dp).clip(RoundedCornerShape(Atlas.rMedium)).background(Atlas.text)
                        .clickable { pick.launch(arrayOf("*/*")) },
                    contentAlignment = Alignment.Center,
                ) {
                    AtlasIcon("plus.svg", 18.dp)
                }
            }
        }
        Column(
            Modifier.fillMaxWidth().weight(1f).verticalScroll(rememberScrollState())
                .padding(horizontal = Atlas.rowX, vertical = Atlas.gLG),
            verticalArrangement = Arrangement.spacedBy(Atlas.gLG),
        ) {
            if (code.isEmpty()) {
                Action(stringResource(R.string.action_connect), true) { onConnect() }
            } else if (busy && view.files.isEmpty()) {
                Line(stringResource(R.string.status_checking), Atlas.tSmall, Atlas.tertiary)
            } else if (view.error.isNotEmpty()) {
                Line(stringResource(R.string.err_server), Atlas.tSmall, Atlas.danger)
            } else if (view.files.isEmpty()) {
                Line(stringResource(R.string.files_none), Atlas.tSmall, Atlas.tertiary)
            }
            if (note.isNotEmpty()) Line(stringResource(R.string.err_upload), Atlas.tSmall, Atlas.danger)
            view.files.forEach { f ->
                Row(
                    Modifier.fillMaxWidth().clip(RoundedCornerShape(Atlas.rMedium)).background(Atlas.surface)
                        .clickable { acting = f }
                        .padding(horizontal = Atlas.rowX, vertical = Atlas.rowY),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    AtlasIcon("drive-harddisk.svg", 18.dp)
                    Box(Modifier.width(Atlas.gLG))
                    Column(Modifier.weight(1f)) {
                        Line(f.name, Atlas.tBody, Atlas.text, FontWeight.Medium)
                        Box(Modifier.height(Atlas.gXS))
                        Line(
                            stringResource(R.string.file_row, humanSize(f.size), when_(f.written), shortName(f.device)),
                            Atlas.tSmall,
                            Atlas.tertiary,
                        )
                    }
                }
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
