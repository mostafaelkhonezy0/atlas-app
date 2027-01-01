package app.freezer.ui

import android.graphics.Bitmap
import android.os.Handler
import android.os.Looper
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.compose.foundation.Image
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
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Dialog
import app.freezer.R
import app.freezer.share.FolderKey
import app.freezer.share.FolderView
import app.freezer.share.ShareClient
import com.google.zxing.BarcodeFormat
import com.google.zxing.qrcode.QRCodeWriter
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale
import kotlin.concurrent.thread

/// A row that acts: the desktop's flat button, the theme's ink on the dark ground.
@Composable
fun Action(text: String, primary: Boolean, onClick: () -> Unit) {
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

/// A machine's own name, short: the desktop writes the computer's name, so a phone shows as its own id.
fun shortName(id: String): String = if (id.length <= 12) id else id.take(10) + "…"

/// The pairing address the desktop's QR carries: crates/rf-app/src/qr.rs, payload - the code, the server, and this device.
fun pairPayload(code: String, server: String, device: String): String {
    fun escape(s: String): String {
        val out = StringBuilder()
        for (b in s.toByteArray()) {
            val c = b.toInt() and 0xFF
            val ch = c.toChar()
            if (ch in 'A'..'Z' || ch in 'a'..'z' || ch in '0'..'9' || ch == '-' || ch == '_' || ch == '.' || ch == '~') {
                out.append(ch)
            } else {
                out.append('%').append("0123456789ABCDEF"[c ushr 4]).append("0123456789ABCDEF"[c and 0x0F])
            }
        }
        return out.toString()
    }
    return "freezer://pair?c=${escape(code)}&s=${escape(server)}&d=${escape(device)}"
}

/// The same picture the desktop draws: the pairing address as a QR code.
fun qrBitmap(payload: String, size: Int): Bitmap? = try {
    val matrix = QRCodeWriter().encode(payload, BarcodeFormat.QR_CODE, size, size)
    val bmp = Bitmap.createBitmap(matrix.width, matrix.height, Bitmap.Config.ARGB_8888)
    for (x in 0 until matrix.width) {
        for (y in 0 until matrix.height) {
            bmp.setPixel(x, y, if (matrix.get(x, y)) android.graphics.Color.BLACK else android.graphics.Color.WHITE)
        }
    }
    bmp
} catch (e: Exception) {
    null
}

/// The code inside the picture the desktop shows ("freezer://pair?c=<code>&s=<server>&d=<device>"), or the bare code if
/// someone printed just that. Empty when the picture holds no code: the page then keeps the code it had.
fun codeFromScan(text: String): String {
    val param = Regex("[?&]c=([0-9a-fA-F]{8,64})").find(text)
    if (param != null) return param.groupValues[1].lowercase()
    val bare = Regex("[0-9a-fA-F]{64}").find(text)
    return bare?.value?.lowercase() ?: ""
}

/// Pairing, as a window over the files: the code, the picture the desktop shows, and the machines that wrote to the folder.
/// The same panel the desktop's shared folder page carries (crates/rf-app/src/pair.rs), in the phone's shape.
@Composable
fun ConnectSheet(onClose: () -> Unit) {
    val context = LocalContext.current
    val main = remember { Handler(Looper.getMainLooper()) }
    val device = remember { deviceId(context) }
    val server = Store.server(context)
    var code by remember { mutableStateOf(Store.code(context)) }
    var view by remember { mutableStateOf(FolderView(emptyList(), emptyList(), "")) }
    var busy by remember { mutableStateOf(false) }
    var on by remember { mutableStateOf(true) }

    fun read(with: String) {
        val key = FolderKey.fromCode(with) ?: return
        busy = true
        thread {
            val answer = ShareClient.index(server, key)
            main.post { view = answer; busy = false }
        }
    }

    LaunchedEffect(Unit) {
        if (code.isNotEmpty()) read(code)
    }

    val scanPrompt = stringResource(R.string.scan_prompt)
    val scan = rememberLauncherForActivityResult(com.journeyapps.barcodescanner.ScanContract()) { result ->
        val found = result.contents?.let { codeFromScan(it) } ?: ""
        if (found.isNotEmpty()) {
            code = found
            Store.setCode(context, found)
            read(found)
        }
    }

    Dialog(onDismissRequest = { onClose() }) {
        Column(
            Modifier.fillMaxWidth().clip(RoundedCornerShape(Atlas.rSection)).background(Atlas.surface)
                .padding(Atlas.padSection).verticalScroll(rememberScrollState()),
            verticalArrangement = Arrangement.spacedBy(Atlas.gLG),
        ) {
            Line(stringResource(R.string.connect_title), Atlas.tTitle, Atlas.text, FontWeight.Bold)
            Line(stringResource(R.string.connect_hint), Atlas.tSmall, Atlas.tertiary, maxLines = 2)
            Row(verticalAlignment = Alignment.CenterVertically) {
                Box(
                    Modifier.weight(1f).clip(RoundedCornerShape(Atlas.rMedium)).background(Atlas.hover)
                        .border(Atlas.hair, Atlas.border, RoundedCornerShape(Atlas.rMedium))
                        .padding(horizontal = 10.dp, vertical = 9.dp),
                ) {
                    if (code.isEmpty()) Line(stringResource(R.string.code_hint), Atlas.tBody, Atlas.tertiary)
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
                Action(stringResource(R.string.action_join), true) {
                    Store.setCode(context, code)
                    read(code)
                }
            }
            Row(verticalAlignment = Alignment.CenterVertically) {
                Action(stringResource(R.string.action_scan), false) {
                    scan.launch(
                        com.journeyapps.barcodescanner.ScanOptions()
                            .setDesiredBarcodeFormats(com.journeyapps.barcodescanner.ScanOptions.QR_CODE)
                            .setPrompt(scanPrompt)
                            .setBeepEnabled(false)
                            .setOrientationLocked(false),
                    )
                }
                Box(Modifier.width(Atlas.gLG))
                Line(stringResource(R.string.scan_hint), Atlas.tSmall, Atlas.tertiary, maxLines = 2)
            }
            val picture = remember(code) {
                if (code.isEmpty()) null else qrBitmap(pairPayload(code, server, device), 480)
            }
            if (picture != null) {
                Box(Modifier.fillMaxWidth(), contentAlignment = Alignment.Center) {
                    Image(
                        bitmap = picture.asImageBitmap(),
                        contentDescription = null,
                        modifier = Modifier.size(180.dp).clip(RoundedCornerShape(Atlas.rMedium)),
                    )
                }
            }
            Line(
                if (busy) stringResource(R.string.status_checking)
                else if (view.error.isNotEmpty()) stringResource(R.string.err_server)
                else if (code.isNotEmpty()) stringResource(R.string.status_joined, view.files.size, view.devices.size)
                else stringResource(R.string.status_hint),
                Atlas.tSmall,
                if (view.error.isNotEmpty()) Atlas.danger else Atlas.tertiary,
                maxLines = 2,
            )
            Row(verticalAlignment = Alignment.CenterVertically) {
                Column(Modifier.weight(1f)) {
                    Line(stringResource(R.string.block_sync), Atlas.tBody, Atlas.text, FontWeight.Medium)
                    Box(Modifier.height(Atlas.gXS))
                    Line(
                        if (on) stringResource(R.string.sync_on) else stringResource(R.string.sync_off),
                        Atlas.tSmall,
                        Atlas.tertiary,
                        maxLines = 2,
                    )
                }
                Switch(on) { on = it }
            }
            if (view.devices.isNotEmpty()) {
                Line(stringResource(R.string.block_devices), Atlas.tSmall, Atlas.tertiary, FontWeight.Medium)
                view.devices.forEach { d ->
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
            Action(stringResource(R.string.action_close), false) { onClose() }
        }
    }
}
