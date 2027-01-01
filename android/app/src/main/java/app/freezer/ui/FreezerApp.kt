package app.freezer.ui

import android.app.Activity
import android.content.Context
import android.os.Handler
import android.os.Looper
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.draw.scale
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.BlendMode
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.ColorFilter
import androidx.compose.ui.graphics.CompositingStrategy
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.window.Dialog
import androidx.core.view.WindowCompat
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import app.freezer.R
import app.freezer.share.FolderKey
import app.freezer.share.FolderLook
import app.freezer.share.FolderView
import app.freezer.share.ShareClient
import kotlin.concurrent.thread
import coil.ImageLoader
import coil.compose.AsyncImage
import coil.decode.SvgDecoder
import coil.request.ImageRequest
import org.json.JSONObject
import java.nio.ByteBuffer

/// The phone's pages: the folder's files first (what a file manager is opened for), then the app's own settings - the same order
/// the desktop's sidebar keeps, and pairing lives inside settings as a page of its own, not on the way in.
enum class Page { Home, Files, Settings }

/// What the app keeps between runs: the folder's code, the server it talks to, and this phone's own name in the folder.
object Store {
    private const val FILE = "freezer"
    private const val CODE = "share_code"
    private const val SERVER = "share_server"
    private const val DEVICE = "device_id"
    private const val THEME = "theme"
    private const val LANGUAGE = "language"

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

    /// The appearance chosen here: the desktop's four, kept by name so a change of order never changes what was picked.
    fun theme(context: Context): ThemeMode =
        when (prefs(context).getString(THEME, "")) {
            "light" -> ThemeMode.Light
            "dark" -> ThemeMode.Dark
            "black" -> ThemeMode.Black
            else -> ThemeMode.System
        }
    fun setTheme(context: Context, value: ThemeMode) {
        val name = when (value) {
            ThemeMode.System -> "system"
            ThemeMode.Light -> "light"
            ThemeMode.Dark -> "dark"
            ThemeMode.Black -> "black"
        }
        prefs(context).edit().putString(THEME, name).apply()
    }

    /// The language chosen here ("en", "ar"), or empty for the phone's own.
    fun language(context: Context): String = prefs(context).getString(LANGUAGE, "") ?: ""
    fun setLanguage(context: Context, value: String) {
        prefs(context).edit().putString(LANGUAGE, value).apply()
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
            AtlasIcon("chevron-left.svg", 18.dp, mirrorInRtl = true)
        }
        Box(Modifier.width(Atlas.gSM))
        Line(title, Atlas.tTitle, Atlas.text, FontWeight.Bold)
    }
}

/// An icon from the desktop's own set (crates/rf-app/assets/icon-themes/Atlas/scalable), drawn as the SVG it is there.
@Composable
fun AtlasIcon(name: String, size: Dp, tint: Color? = Atlas.text, mirrorInRtl: Boolean = false) {
    val context = LocalContext.current
    val loader = remember(context) {
        ImageLoader.Builder(context).components { add(SvgDecoder.Factory()) }.build()
    }
    // the set is drawn in the theme's ink: the files carry the dark theme's near-white, which would vanish on a light page
    val ink = tint
    // a chevron points the way the page reads: mirrored, it points the other way in Arabic
    val rtl = LocalLayoutDirection.current == LayoutDirection.Rtl
    AsyncImage(
        model = ImageRequest.Builder(context).data("file:///android_asset/icons/$name").build(),
        imageLoader = loader,
        contentDescription = null,
        colorFilter = ink?.let { ColorFilter.tint(it) },
        modifier = Modifier.size(size).then(if (mirrorInRtl && rtl) Modifier.scale(-1f, 1f) else Modifier),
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

/// One row of settings: a name on the left, the value it holds on the right, and a tap that changes it.
@Composable
private fun SettingRow(name: String, value: String, onClick: (() -> Unit)?) {
    Row(
        Modifier.fillMaxWidth().clip(RoundedCornerShape(Atlas.rMedium)).background(Atlas.surface)
            .then(onClick?.let { act -> Modifier.clickable { act() } } ?: Modifier)
            .padding(horizontal = Atlas.rowX, vertical = Atlas.rowY),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Line(name, Atlas.tBody, Atlas.text, FontWeight.Medium)
        Box(Modifier.weight(1f))
        Line(value, Atlas.tSmall, Atlas.tertiary)
        if (onClick != null) {
            Box(Modifier.width(Atlas.gLG))
            AtlasIcon("chevron-right.svg", 16.dp, mirrorInRtl = true)
        }
    }
}

/// The choices a row opens: the theme's four, or the two languages. The chosen one carries the theme's ink, the way the desktop's
/// own bar marks the part that is on.
@Composable
private fun ChoiceSheet(title: String, options: List<String>, chosen: Int, onPick: (Int) -> Unit, onClose: () -> Unit) {
    Dialog(onDismissRequest = onClose) {
        Column(
            Modifier.fillMaxWidth().clip(RoundedCornerShape(Atlas.rSection)).background(Atlas.surface)
                .padding(Atlas.padSection),
            verticalArrangement = Arrangement.spacedBy(Atlas.gSM),
        ) {
            Line(title, Atlas.tTitle, Atlas.text, FontWeight.Bold)
            Box(Modifier.height(Atlas.gXS))
            options.forEachIndexed { i, label ->
                Row(
                    Modifier.fillMaxWidth().clip(RoundedCornerShape(Atlas.rMedium))
                        .background(if (i == chosen) Atlas.hover else Atlas.surface)
                        .clickable { onPick(i) }
                        .padding(horizontal = 12.dp, vertical = 10.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Line(label, Atlas.tBody, Atlas.text, if (i == chosen) FontWeight.Medium else FontWeight.Normal)
                    Box(Modifier.weight(1f))
                    if (i == chosen) Line("\u2713", Atlas.tBody, Atlas.text)
                }
            }
            Box(Modifier.height(Atlas.gXS))
            Action(stringResource(R.string.action_close), false) { onClose() }
        }
    }
}

/// The app's own settings, in the desktop's shape: a name on the left, the value on the right. Appearance and language are the
/// desktop's own two settings (crates/rf-app/src/settings.rs), with the desktop's four appearances and its two languages.
@Composable
private fun SettingsPage(onConnect: () -> Unit) {
    val context = LocalContext.current
    var paired by remember { mutableStateOf(Store.code(context).isNotEmpty()) }
    var choosing by remember { mutableStateOf("") }
    LaunchedEffect(Unit) { paired = Store.code(context).isNotEmpty() }

    val mode = Atlas.mode
    val language = Store.language(context)
    val themeValue = stringResource(
        when (mode) {
            ThemeMode.System -> R.string.theme_system
            ThemeMode.Light -> R.string.theme_light
            ThemeMode.Dark -> R.string.theme_dark
            ThemeMode.Black -> R.string.theme_black
        },
    )
    val languageValue = stringResource(if (language == "ar") R.string.language_arabic else R.string.language_english)

    Column(Modifier.fillMaxSize().background(Atlas.bg).padding(horizontal = Atlas.rowX).verticalScroll(rememberScrollState())) {
        Box(Modifier.height(Atlas.gLG))
        Column(verticalArrangement = Arrangement.spacedBy(Atlas.gLG)) {
            Row(
                Modifier.fillMaxWidth().clip(RoundedCornerShape(Atlas.rMedium)).background(Atlas.surface)
                    .clickable { onConnect() }
                    .padding(horizontal = Atlas.rowX, vertical = Atlas.rowY),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                AtlasIcon("folder.svg", 18.dp, tint = null)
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
                AtlasIcon("chevron-right.svg", 16.dp, mirrorInRtl = true)
            }
            SettingRow(stringResource(R.string.settings_theme), themeValue) { choosing = "theme" }
            SettingRow(stringResource(R.string.settings_language), languageValue) { choosing = "language" }
            SettingRow(stringResource(R.string.settings_about), stringResource(R.string.settings_version), null)
        }
    }

    val modes = listOf(ThemeMode.System, ThemeMode.Light, ThemeMode.Dark, ThemeMode.Black)
    if (choosing == "theme") {
        ChoiceSheet(
            stringResource(R.string.settings_theme),
            listOf(
                stringResource(R.string.theme_system),
                stringResource(R.string.theme_light),
                stringResource(R.string.theme_dark),
                stringResource(R.string.theme_black),
            ),
            modes.indexOf(mode),
            { i ->
                Store.setTheme(context, modes[i])
                Atlas.mode = modes[i]
                choosing = ""
            },
            { choosing = "" },
        )
    }
    if (choosing == "language") {
        val tags = listOf("en", "ar")
        ChoiceSheet(
            stringResource(R.string.settings_language),
            listOf(stringResource(R.string.language_english), stringResource(R.string.language_arabic)),
            tags.indexOf(language),
            { i ->
                choosing = ""
                Store.setLanguage(context, tags[i])
                // the page is drawn in the new language from its first frame: the activity is built again
                (context as? Activity)?.recreate()
            },
            { choosing = "" },
        )
    }
}




/// The design file's own folder set, as it ships in the page Mohamed sent: 13 coloured folder bases with their gradients, 71
/// glyphs, and the accent each base carries. A folder's look is one base, one glyph and an accent - composed exactly the way the
/// page composes them, so the phone draws the design's picture and not an approximation of it.
class FolderDesign(private val defs: String, val bases: List<String>, val glyphs: List<String>, private val accents: List<String>) {

    /// The page's own svg(): the base, with the glyph inside it filled with the accent and its light shadow, and the gradients.
    fun compose(base: Int, glyph: Int, accent: String?): String {
        val path = glyphs.getOrElse(glyph) { "" }
        val fill = accent ?: accents.getOrElse(base) { "#4ba3e3" }
        val drawn = if (path.isEmpty()) {
            bases[base]
        } else {
            bases[base].replace("</svg>", "<path class=\"gl\" style=\"filter:drop-shadow(0 1px 0 rgba(255,255,255,.55))\" fill=\"$fill\" d=\"$path\"/></svg>")
        }
        return drawn.replaceFirst(">", "><defs>$defs</defs>")
    }

    companion object {
        fun load(context: android.content.Context): FolderDesign? = try {
            val text = context.assets.open("folder-design.json").bufferedReader().use { it.readText() }
            val json = JSONObject(text)
            val bases = json.getJSONArray("BASE")
            val glyphs = json.getJSONArray("I")
            val colours = json.getJSONArray("T")
            FolderDesign(
                defs = json.getString("defs"),
                bases = (0 until bases.length()).map { bases.getString(it) },
                glyphs = (0 until glyphs.length()).map { glyphs.getJSONArray(it).getString(1) },
                accents = (0 until colours.length()).map { colours.getJSONArray(it).getString(4) },
            )
        } catch (e: Exception) {
            null
        }
    }
}
/// The folder's own mark: the design file's composed picture (a coloured folder base with a glyph in its accent), and the design's
/// own blue folder when nothing was chosen at all.
@Composable
fun FolderMark(look: FolderLook?, size: Dp) {
    val context = LocalContext.current
    val design = remember { FolderDesign.load(context) }
    if (design != null && look != null && look.base in design.bases.indices && look.glyph in design.glyphs.indices) {
        val svg = remember(look.base, look.glyph, look.accent) { design.compose(look.base, look.glyph, look.accent) }
        val bytes = remember(svg) { svg.toByteArray(Charsets.UTF_8) }
        val loader = remember(context) {
            ImageLoader.Builder(context).components { add(SvgDecoder.Factory()) }.build()
        }
        AsyncImage(
            model = ImageRequest.Builder(context).data(ByteBuffer.wrap(bytes)).build(),
            imageLoader = loader,
            contentDescription = null,
            modifier = Modifier.size(size),
        )
        return
    }
    AtlasIcon(look?.icon ?: "folder.svg", size, tint = look?.colour?.let { Color(it) })
}

/// The app's front page: the shared folder as one place, with its own blue folder and how much is in it, the way the desktop's
/// home lists its places. A tap opens the folder; the gear opens the settings.
@Composable
private fun HomePage(onOpenFolder: () -> Unit, onSettings: () -> Unit, refreshKey: Int) {
    val context = LocalContext.current
    val server = Store.server(context)
    var view by remember { mutableStateOf(FolderView(emptyList(), emptyList(), "")) }
    var paired by remember { mutableStateOf(Store.code(context).isNotEmpty()) }
    val cdSettings = stringResource(R.string.cd_settings)
    val when_ = if (view.devices.isEmpty()) "" else when_(view.devices[0].written)
    val source = if (view.devices.isEmpty()) "" else shortName(view.devices[0].id)

    val main = remember { Handler(Looper.getMainLooper()) }
    LaunchedEffect(refreshKey) {
        paired = Store.code(context).isNotEmpty()
        val key = FolderKey.fromCode(Store.code(context)) ?: return@LaunchedEffect
        thread {
            val answer = ShareClient.index(server, key)
            main.post { view = answer }
        }
    }

    Column(Modifier.fillMaxSize().background(Atlas.bg)) {
        Row(
            Modifier.fillMaxWidth().padding(start = Atlas.rowX, end = Atlas.gSM, top = 10.dp, bottom = Atlas.gSM),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Line(stringResource(R.string.app_name), Atlas.tTitle, Atlas.text, FontWeight.Bold)
            Box(Modifier.weight(1f))
            Box(
                Modifier.size(40.dp).clip(RoundedCornerShape(Atlas.rMedium))
                    .semantics { contentDescription = cdSettings }
                    .clickable { onSettings() },
                contentAlignment = Alignment.Center,
            ) {
                AtlasIcon("ellipsis.svg", 18.dp)
            }
        }
        Row(
            Modifier.fillMaxWidth().padding(horizontal = Atlas.rowX).clip(RoundedCornerShape(Atlas.rMedium))
                .background(Atlas.surface).clickable { onOpenFolder() }
                .padding(horizontal = Atlas.rowX, vertical = Atlas.rowY),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            FolderMark(view.look, 40.dp)
            Box(Modifier.width(14.dp))
            Column(Modifier.weight(1f)) {
                Line(stringResource(R.string.settings_connect), Atlas.tBody, Atlas.text, FontWeight.SemiBold)
                Box(Modifier.height(Atlas.gXS))
                Line(
                    if (!paired) stringResource(R.string.settings_connect_none)
                    else stringResource(R.string.home_folder_line, view.files.size, source, when_),
                    Atlas.tSmall,
                    Atlas.tertiary,
                )
            }
            AtlasIcon("chevron-right.svg", 16.dp, mirrorInRtl = true)
        }
    }
}

/// The app: the folder's files, and settings behind the way in at the top.
@Composable
fun FreezerApp() {
    val context = LocalContext.current
    val systemDark = isSystemInDarkTheme()
    val view = LocalView.current
    // the appearance the settings hold, read once and kept in the tokens every page draws from
    LaunchedEffect(Unit) { Atlas.mode = Store.theme(context) }
    val drawn = when (Atlas.mode) {
        ThemeMode.System -> if (systemDark) ThemeMode.Dark else ThemeMode.Light
        else -> Atlas.mode
    }
    SideEffect { Atlas.resolved = drawn }
    // the phone's own status and navigation bars follow the appearance too, or its icons vanish into the page
    SideEffect {
        val window = (view.context as? Activity)?.window ?: return@SideEffect
        val light = drawn == ThemeMode.Light
        WindowCompat.getInsetsController(window, view).isAppearanceLightStatusBars = light
        WindowCompat.getInsetsController(window, view).isAppearanceLightNavigationBars = light
    }
    val page = remember { mutableStateOf(Page.Home) }
    var connect by remember { mutableStateOf(false) }
    var paired by remember { mutableStateOf(Store.code(context).isNotEmpty()) }
    var reload by remember { mutableStateOf(0) }

    Column(Modifier.fillMaxSize().background(Atlas.bg).systemBarsPadding()) {
        when (page.value) {
            Page.Home -> HomePage(
                onOpenFolder = { page.value = Page.Files },
                onSettings = { page.value = Page.Settings },
                refreshKey = reload,
            )
            Page.Files -> FilesScreen(
                onConnect = { connect = true },
                onSettings = { page.value = Page.Settings },
                onBack = { page.value = Page.Home },
                refreshKey = reload,
            )
            Page.Settings -> {
                TopBar(stringResource(R.string.nav_settings)) { page.value = Page.Home }
                SettingsPage(onConnect = { connect = true })
            }
        }
    }

    if (connect) {
        ConnectSheet(
            onClose = {
                connect = false
                paired = Store.code(context).isNotEmpty()
                reload++  // a code may have just been written: the page behind the window reads the folder again
            },
        )
    }
}
