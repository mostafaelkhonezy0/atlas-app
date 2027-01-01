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

/// The phone's pages: the folder's files first (what a file manager is opened for), then the app's own settings - the same order
/// the desktop's sidebar keeps, and pairing lives inside settings as a page of its own, not on the way in.
enum class Page { Files, Settings }

/// What the app keeps between runs: the folder's code, the server it talks to, and this phone's own name in the folder.
object Store {
    private const val FILE = "freezer"
    private const val CODE = "share_code"
    private const val SERVER = "share_server"
    private const val DEVICE = "device_id"

    private fun prefs(context: Context) = context.getSharedPreferences(FILE, Context.MODE_PRIVATE)

    fun code(context: Context): String = prefs(context).getString(CODE, "") ?: ""
    fun setCode(context: Context, value: String) {
        prefs(context).edit().putString(CODE, value).apply()
    }

    fun server(context: Context): String {
        val kept = prefs(context).getString(SERVER, "") ?: ""
        return if (kept.isEmpty()) app.freezer.share.DEFAULT_SERVER else kept
    }
    fun setServer(context: Context, value: String) {
        prefs(context).edit().putString(SERVER, value).apply()
    }

    fun device(context: Context): String = prefs(context).getString(DEVICE, "") ?: ""
    fun setDevice(context: Context, value: String) {
        prefs(context).edit().putString(DEVICE, value).apply()
    }
}

/// One line of text with the design's own type.
@Composable
fun Line(text: String, size: androidx.compose.ui.unit.TextUnit, colour: Color, weight: FontWeight = FontWeight.Normal, maxLines: Int = 1) {
    BasicText(
        text = text,
        style = TextStyle(color = colour, fontSize = size, fontFamily = plex(), fontWeight = weight),
        maxLines = maxLines,
        overflow = TextOverflow.Ellipsis,
    )
}

/// A page's top line: the arrow back and the page's name, the way the desktop's own pages carry their title.
@Composable
fun TopBar(title: String, onBack: () -> Unit) {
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
        Line(title, Atlas.tTitle, Atlas.text, FontWeight.Bold)
    }
}

/// An icon from the desktop's own set (crates/rf-app/assets/icon-themes/Atlas/scalable), drawn as the SVG it is there.
@Composable
fun AtlasIcon(name: String, size: Dp) {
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

/// The desktop's own switch, number for number: crates/rf-app/src/design/switch.rs - a 54 x 30 track at radius 7.5, the knob
/// 24 x 24 at radius 5.5 sitting 3 px in, and the three lines on it. The theme's ink when on, the border when off, the knob the
/// surface colour, the lines the second ink. Not a capsule and not Android's own switch.
@Composable
fun Switch(on: Boolean, onChange: (Boolean) -> Unit) {
    Box(
        Modifier
            .width(54.dp)
            .height(30.dp)
            .clip(RoundedCornerShape(7.5.dp))
            .background(if (on) Atlas.text else Atlas.border)
            .clickable { onChange(!on) },
    ) {
        Box(
            Modifier
                .padding(start = if (on) 27.dp else 3.dp, top = 3.dp)
                .size(24.dp)
                .clip(RoundedCornerShape(5.5.dp))
                .background(Atlas.surface),
            contentAlignment = Alignment.Center,
        ) {
            Row(horizontalArrangement = Arrangement.spacedBy(2.dp), verticalAlignment = Alignment.CenterVertically) {
                repeat(3) {
                    Box(Modifier.width(2.dp).height(10.5.dp).clip(RoundedCornerShape(1.dp)).background(Atlas.secondary))
                }
            }
        }
    }
}

/// The app's own settings, in the desktop's shape: a name on the left, the value on the right.
@Composable
private fun SettingsPage(onConnect: () -> Unit) {
    val context = LocalContext.current
    var paired by remember { mutableStateOf(Store.code(context).isNotEmpty()) }
    LaunchedEffect(Unit) { paired = Store.code(context).isNotEmpty() }
    Column(Modifier.fillMaxSize().background(Atlas.bg).padding(horizontal = Atlas.rowX).verticalScroll(rememberScrollState())) {
        Box(Modifier.height(Atlas.gLG))
        Column(verticalArrangement = Arrangement.spacedBy(Atlas.gLG)) {
            Row(
                Modifier.fillMaxWidth().clip(RoundedCornerShape(Atlas.rMedium)).background(Atlas.surface)
                    .clickable { onConnect() }
                    .padding(horizontal = Atlas.rowX, vertical = Atlas.rowY),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                AtlasIcon("folder.svg", 18.dp)
                Box(Modifier.width(Atlas.gLG))
                Column(Modifier.weight(1f)) {
                    Line(stringResource(R.string.settings_connect), Atlas.tBody, Atlas.text, FontWeight.Medium)
                    Box(Modifier.height(Atlas.gXS))
                    Line(
                        stringResource(if (paired) R.string.settings_connect_paired else R.string.settings_connect_none),
                        Atlas.tSmall,
                        Atlas.tertiary,
                    )
                }
                AtlasIcon("chevron-right.svg", 16.dp)
            }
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
                    Line(name, Atlas.tBody, Atlas.text, FontWeight.Medium)
                    Box(Modifier.weight(1f))
                    Line(value, Atlas.tSmall, Atlas.tertiary)
                }
            }
        }
    }
}

/// The app: the folder's files, and settings behind the way in at the top.
@Composable
fun FreezerApp() {
    val context = LocalContext.current
    val page = remember { mutableStateOf(Page.Files) }
    var connect by remember { mutableStateOf(false) }
    var paired by remember { mutableStateOf(Store.code(context).isNotEmpty()) }

    Column(Modifier.fillMaxSize().background(Atlas.bg).systemBarsPadding()) {
        when (page.value) {
            Page.Files -> {
                Row(
                    Modifier.fillMaxWidth().padding(start = Atlas.gSM, end = Atlas.gSM, top = 6.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Box(
                        Modifier.size(40.dp).clip(RoundedCornerShape(Atlas.rMedium)).clickable { page.value = Page.Settings },
                        contentAlignment = Alignment.Center,
                    ) {
                        AtlasIcon("settings.svg", 18.dp)
                    }
                }
                FilesScreen(onConnect = { connect = true })
            }
            Page.Settings -> {
                TopBar(stringResource(R.string.nav_settings)) { page.value = Page.Files }
                SettingsPage(onConnect = { connect = true })
            }
        }
    }

    if (connect) {
        ConnectSheet(
            onClose = {
                connect = false
                paired = Store.code(context).isNotEmpty()
            },
        )
    }
}
