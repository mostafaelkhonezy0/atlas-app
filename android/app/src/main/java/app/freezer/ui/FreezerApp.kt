package app.freezer.ui

import android.content.Context
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import app.freezer.R
import coil.ImageLoader
import coil.compose.AsyncImage
import coil.decode.SvgDecoder
import coil.request.ImageRequest
import kotlin.concurrent.thread

/// The pages the phone has, in the order the desktop's own sidebar lists them: the shared folder first (the page a person came
/// for), then the machines that wrote to it, then the app's own settings. A page is opened from the home list and comes back with
/// the arrow at its top left - the desktop's sidebar and page, in the phone's shape, never a bottom bar or a drawer.
enum class Page { Home, Shared, Devices, Settings }

/// The code a person typed, kept between runs: the shared page, the devices page and the next start all read the same one.
object Store {
    private const val FILE = "freezer"
    private const val CODE = "share_code"
    fun code(context: Context): String =
        context.getSharedPreferences(FILE, Context.MODE_PRIVATE).getString(CODE, "") ?: ""
    fun setCode(context: Context, value: String) {
        context.getSharedPreferences(FILE, Context.MODE_PRIVATE).edit().putString(CODE, value).apply()
    }
}

/// One line of text with the design's own type.
@Composable
fun Text(text: String, size: androidx.compose.ui.unit.TextUnit, colour: Color, weight: FontWeight = FontWeight.Normal, lines: Int = 1) {
    BasicText(
        text = text,
        style = TextStyle(color = colour, fontSize = size, fontFamily = plex(), fontWeight = weight),
        maxLines = lines,
        overflow = TextOverflow.Ellipsis,
    )
}

/// A page's top line: the arrow back and the page's name, the way the desktop's own pages carry their title.
@Composable
private fun TopBar(title: String, onBack: () -> Unit) {
    Row(
        Modifier.fillMaxWidth().padding(start = Atlas.gSM, end = Atlas.rowX, top = 10.dp, bottom = Atlas.gSM),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(
            Modifier.size(40.dp).clip(RoundedCornerShape(Atlas.rMedium)).clickable { onBack() },
            contentAlignment = Alignment.Center,
        ) {
            // (the desktop's own chevron-left, from crates/rf-ui/assets/icons)
            AtlasIcon("chevron-left.svg", 18.dp)
        }
        Box(Modifier.width(Atlas.gSM))
        Text(title, Atlas.tTitle, Atlas.text, FontWeight.Bold)
    }
}

/// An icon from the desktop's own set (crates/rf-app/assets/icon-themes/Atlas/scalable), drawn as the SVG it is there.
@Composable
private fun AtlasIcon(name: String, size: Dp) {
    val context = LocalContext.current
    val loader = remember(context) {
        ImageLoader.Builder(context).components { add(SvgDecoder.Factory()) }.build()
    }
    AsyncImage(
        model = ImageRequest.Builder(context).data("file:///android_asset/icons/$name").build(),
        imageLoader = loader,
        contentDescription = null,
        modifier = Modifier.size(size),
    )
}

/// One row of the home list: the name, what it holds, and the way in.
@Composable
private fun SectionRow(icon: String, title: String, note: String, onClick: () -> Unit) {
    Row(
        Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(Atlas.rMedium))
            .background(Atlas.surface)
            .clickable { onClick() }
            .padding(horizontal = Atlas.rowX, vertical = Atlas.rowY),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        AtlasIcon(icon, 20.dp)
        Box(Modifier.width(Atlas.gXXL))
        Column(Modifier.weight(1f)) {
            Text(title, Atlas.tBody, Atlas.text, FontWeight.Medium)
            if (note.isNotEmpty()) {
                Box(Modifier.height(Atlas.gXS))
                Text(note, Atlas.tSmall, Atlas.tertiary)
            }
        }
        AtlasIcon("chevron-right.svg", 16.dp)
    }
}

/// The start: the app's name and the pages, as the desktop's sidebar lists them.
@Composable
private fun Home(onOpen: (Page) -> Unit) {
    Column(
        Modifier.fillMaxSize().padding(horizontal = Atlas.rowX).verticalScroll(rememberScrollState()),
    ) {
        Box(Modifier.height(18.dp))
        Text(stringResource(R.string.app_name), 22.sp, Atlas.text, FontWeight.Bold)
        Box(Modifier.height(Atlas.gXS))
        Text(stringResource(R.string.shared_subtitle), Atlas.tSmall, Atlas.tertiary)
        Box(Modifier.height(Atlas.gXXL * 2))
        Column(verticalArrangement = Arrangement.spacedBy(Atlas.gLG)) {
            SectionRow("folder.svg", stringResource(R.string.nav_shared), stringResource(R.string.status_hint)) { onOpen(Page.Shared) }
            SectionRow("device.svg", stringResource(R.string.nav_devices), stringResource(R.string.devices_hint)) { onOpen(Page.Devices) }
            SectionRow("settings.svg", stringResource(R.string.nav_settings), "") { onOpen(Page.Settings) }
        }
    }
}

/// The machines the server has seen in this folder: the same rows the shared page shows, on a page of their own.
@Composable
private fun DevicesPage() {
    val context = LocalContext.current
    var index by remember { mutableStateOf(ShareIndex(emptyList(), emptyList(), "")) }
    var busy by remember { mutableStateOf(true) }
    val main = remember { android.os.Handler(android.os.Looper.getMainLooper()) }
    val code = Store.code(context)
    LaunchedEffect(code) {
        if (code.isEmpty()) {
            busy = false
        } else {
            thread {
                val answer = readIndex(code)
                main.post { index = answer; busy = false }
            }
        }
    }
    Column(Modifier.fillMaxSize().padding(horizontal = Atlas.rowX).verticalScroll(rememberScrollState())) {
        Box(Modifier.height(Atlas.gLG))
        if (code.isEmpty()) {
            Text(stringResource(R.string.devices_need_code), Atlas.tSmall, Atlas.tertiary, lines = 3)
            return@Column
        }
        if (busy) {
            Text(stringResource(R.string.status_checking), Atlas.tSmall, Atlas.tertiary)
            return@Column
        }
        if (index.devices.isEmpty()) {
            Text(stringResource(R.string.devices_none), Atlas.tSmall, Atlas.tertiary)
            return@Column
        }
        Column(verticalArrangement = Arrangement.spacedBy(Atlas.gLG)) {
            index.devices.forEach { d ->
                Row(
                    Modifier.fillMaxWidth().clip(RoundedCornerShape(Atlas.rMedium)).background(Atlas.surface)
                        .padding(horizontal = Atlas.rowX, vertical = Atlas.rowY),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    AtlasIcon("device.svg", 18.dp)
                    Box(Modifier.width(Atlas.gLG))
                    Column(Modifier.weight(1f)) {
                        Text(shortName(d.id), Atlas.tBody, Atlas.text, FontWeight.Medium)
                        Box(Modifier.height(Atlas.gXS))
                        Text(stringResource(R.string.device_row, d.files, when_(d.written)), Atlas.tSmall, Atlas.tertiary)
                    }
                }
            }
        }
    }
}

/// The app's own settings, in the desktop's shape: a name on the left, the value on the right.
@Composable
private fun SettingsPage() {
    Column(Modifier.fillMaxSize().padding(horizontal = Atlas.rowX).verticalScroll(rememberScrollState())) {
        Box(Modifier.height(Atlas.gLG))
        Column(verticalArrangement = Arrangement.spacedBy(Atlas.gLG)) {
            listOf(
                stringResource(R.string.settings_language) to stringResource(R.string.settings_language_value),
                stringResource(R.string.settings_theme) to stringResource(R.string.settings_theme_value),
                stringResource(R.string.settings_about) to stringResource(R.string.settings_version),
            ).forEach { (name, value) ->
                Row(
                    Modifier.fillMaxWidth().clip(RoundedCornerShape(Atlas.rMedium)).background(Atlas.surface)
                        .padding(horizontal = Atlas.rowX, vertical = Atlas.rowY),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Text(name, Atlas.tBody, Atlas.text, FontWeight.Medium)
                    Box(Modifier.weight(1f))
                    Text(value, Atlas.tSmall, Atlas.tertiary)
                }
            }
        }
    }
}

/// The app: one page at a time, each with its own name and the way back.
@Composable
fun FreezerApp() {
    val page = remember { mutableStateOf(Page.Home) }
    Column(Modifier.fillMaxSize().background(Atlas.bg).systemBarsPadding()) {
        when (page.value) {
            Page.Home -> Home { page.value = it }
            Page.Shared -> {
                TopBar(stringResource(R.string.nav_shared)) { page.value = Page.Home }
                SharedFolderScreen(showTitle = false)
            }
            Page.Devices -> {
                TopBar(stringResource(R.string.nav_devices)) { page.value = Page.Home }
                DevicesPage()
            }
            Page.Settings -> {
                TopBar(stringResource(R.string.nav_settings)) { page.value = Page.Home }
                SettingsPage()
            }
        }
    }
}
