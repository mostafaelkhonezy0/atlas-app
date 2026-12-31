package app.freezer.ui

import android.content.Context
import android.os.Environment
import android.os.StatFs
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.systemBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import coil.ImageLoader
import coil.compose.AsyncImage
import coil.decode.SvgDecoder
import coil.request.ImageRequest
import java.io.File
import java.util.Locale

/// One drive as Home shows it: the picture, the name, the fill bar and "X free of Y".
data class DriveRow(val name: String, val free: Long, val total: Long, val icon: String, val removable: Boolean)

/// The phone's storage, the way Home reads a computer's drives. Pure Android: no Material anywhere.
fun drives(context: Context): List<DriveRow> {
    val out = ArrayList<DriveRow>()
    val internal = Environment.getDataDirectory()
    out.add(reading("Internal storage", internal, "icons/drive-harddisk.svg", false))
    // a card in the slot, when there is one: the second entry of the app's external folders is on it
    val dirs = context.getExternalFilesDirs(null)
    if (dirs.size > 1 && dirs[1] != null) {
        val root = dirs[1]!!
        var up: File? = root
        while (up != null && up.parentFile != null && up.parentFile!!.absolutePath != "/") up = up.parentFile
        if (up != null) out.add(reading("SD card", up, "icons/drive-removable-media.svg", true))
    }
    return out
}

private fun reading(name: String, dir: File, icon: String, removable: Boolean): DriveRow {
    return try {
        val stat = StatFs(dir.absolutePath)
        DriveRow(name, stat.availableBytes, stat.totalBytes, icon, removable)
    } catch (e: Exception) {
        DriveRow(name, 0L, 0L, icon, removable)
    }
}

/// The desktop's size wording ("24.7 GB free of 150 GB" on a Home tile).
fun size(bytes: Long): String {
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

private val loader = mutableMapOf<Context, ImageLoader>()

private fun imageLoader(context: Context): ImageLoader = loader.getOrPut(context) {
    ImageLoader.Builder(context).components { add(SvgDecoder.Factory()) }.build()
}

@Composable
private fun Picture(icon: String, size: Dp) {
    val context = LocalContext.current
    AsyncImage(
        model = ImageRequest.Builder(context).data("file:///android_asset/$icon").build(),
        contentDescription = null,
        imageLoader = remember(context) { imageLoader(context) },
        modifier = Modifier.size(size),
    )
}

@Composable
private fun Label(text: String, size: androidx.compose.ui.unit.TextUnit, colour: androidx.compose.ui.graphics.Color, weight: FontWeight = FontWeight.Normal, maxLines: Int = 1) {
    BasicText(
        text = text,
        style = TextStyle(color = colour, fontSize = size, fontFamily = Plex, fontWeight = weight),
        maxLines = maxLines,
        overflow = TextOverflow.Ellipsis,
    )
}

/// A section: the surface at radius 18 with 16 px of padding, a hairline around it, and a title above its rows.
@Composable
private fun Section(title: String, content: @Composable () -> Unit) {
    Column(
        Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(Atlas.rSection))
            .background(Atlas.surface)
            .padding(Atlas.padSection),
    ) {
        Label(title, Atlas.tSmall, Atlas.tertiary, FontWeight.Medium)
        Box(Modifier.height(Atlas.gXXL))
        content()
    }
}

/// One drive: the picture at the side, then the name, the fill bar and the free-of-total line, as the desktop's tile has them.
@Composable
private fun DriveCard(d: DriveRow) {
    val used = if (d.total > 0) (d.total - d.free).toFloat() / d.total.toFloat() else 0f
    Row(
        Modifier.fillMaxWidth().padding(vertical = Atlas.gLG),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Picture(d.icon, 34.dp)
        Box(Modifier.width(Atlas.gXXL))
        Column(Modifier.fillMaxWidth()) {
            Label(d.name, Atlas.tBody, Atlas.text, FontWeight.Medium)
            Box(Modifier.height(Atlas.gXS))
            // the bar: a full track in the pressed grey, the fill in the theme's ink, a hairline radius
            Box(
                Modifier
                    .fillMaxWidth()
                    .height(3.dp)
                    .clip(RoundedCornerShape(999.dp))
                    .background(Atlas.pressed),
            ) {
                Box(
                    Modifier
                        .fillMaxWidth(used.coerceIn(0f, 1f))
                        .height(3.dp)
                        .clip(RoundedCornerShape(999.dp))
                        .background(Atlas.text),
                )
            }
            Box(Modifier.height(Atlas.gMD))
            Label("${size(d.free)} free of ${size(d.total)}", Atlas.tTiny, Atlas.tertiary)
        }
    }
}

@Composable
private fun PlaceRow(icon: String, name: String) {
    Row(
        Modifier.fillMaxWidth().padding(vertical = Atlas.gLG),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Picture(icon, 22.dp)
        Box(Modifier.width(Atlas.gXXL))
        Label(name, Atlas.tBody, Atlas.text)
    }
}

/// Home, as the desktop's Home is: This PC, the drives, then Quick access.
@Composable
fun HomeScreen() {
    val context = LocalContext.current
    val rows = remember(context) { drives(context) }
    Column(
        Modifier
            .fillMaxSize()
            .background(Atlas.bg)
            .systemBarsPadding()
            .verticalScroll(rememberScrollState())
            .padding(horizontal = Atlas.padSection),
    ) {
        Box(Modifier.height(Atlas.padSection))
        Row(verticalAlignment = Alignment.CenterVertically) {
            Picture("icons/atlas.svg", 22.dp)
            Box(Modifier.width(Atlas.gLG))
            Label("This PC", 20.sp, Atlas.text, FontWeight.Bold)
        }
        Box(Modifier.height(Atlas.gXS))
        Label("Freezer for Android", Atlas.tSmall, Atlas.tertiary)
        Box(Modifier.height(Atlas.gXXL))
        Section("Devices and drives") {
            Column(verticalArrangement = Arrangement.Top) {
                rows.forEach { DriveCard(it) }
            }
        }
        Box(Modifier.height(Atlas.gXXL))
        Section("Quick access") {
            Column {
                PlaceRow("icons/folder-documents.svg", "Documents")
                PlaceRow("icons/folder-downloads.svg", "Downloads")
                PlaceRow("icons/folder-pictures.svg", "Pictures")
                PlaceRow("icons/folder-music.svg", "Music")
                PlaceRow("icons/folder-video.svg", "Videos")
                PlaceRow("icons/user-home.svg", "Home")
            }
        }
        Box(Modifier.height(Atlas.gXXL))
        Section("Shared folder") {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Picture("icons/folder.svg", 22.dp)
                Box(Modifier.width(Atlas.gXXL))
                Column {
                    Label("Not connected yet", Atlas.tBody, Atlas.text, FontWeight.Medium)
                    Label("Pair with the computer and the folder shows here", Atlas.tSmall, Atlas.tertiary, maxLines = 2)
                }
            }
        }
        Box(Modifier.height(Atlas.padSection))
    }
}
