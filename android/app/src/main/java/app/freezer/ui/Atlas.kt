package app.freezer.ui

import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.text.font.Font
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import app.freezer.R

// The desktop's own tokens, copied number for number: crates/rf-app/src/theme.rs (Palette::dark) for the colours and
// crates/rf-ui/src/tokens.rs for the corners and the pixel ladder. Nothing here is invented and nothing is Material's.
object Atlas {
    // ---- colour (dark is the default; the desktop's dark palette)
    val bg = Color(0xFF16161A)          // window_bg / content_bg
    val sidebar = Color(0xFF1A1A1F)     // sidebar_bg
    val surface = Color(0xFF1F1F24)     // tile_bg, address_bg
    val hover = Color(0xFF23232A)       // hover, divider, selection
    val pressed = Color(0xFF2A2A32)     // pressed
    val border = Color(0xFF34343C)      // border
    val text = Color(0xFFF2F0EC)
    val secondary = Color(0xFFB6B2AC)
    val tertiary = Color(0xFF8A8680)
    val accent = Color(0xFFFFFFFF)      // the theme's own ink: white in the dark theme
    val onAccent = Color(0xFF16161A)
    val danger = Color(0xFFFF9A8F)

    // ---- corners (radius module)
    val rSmall = 6.dp      // radius::SMALL
    val rMedium = 8.dp     // radius::MEDIUM
    val rLarge = 12.dp     // radius::LARGE
    val rSection = 18.dp   // a section is the surface at 18 with 16 px of padding (DESIGN.md)

    // ---- the pixel ladder (gap module): the fixed parts step 2/4/6/8/10/12
    val gXS = 2.dp
    val gSM = 4.dp
    val gMD = 6.dp
    val gLG = 8.dp
    val gXL = 10.dp
    val gXXL = 12.dp
    val padSection = 16.dp
    val rowY = 12.dp
    val rowX = 16.dp
    val hair = 1.dp        // BORDER

    // ---- type: IBM Plex Sans at the desktop's scale (12 / 14 / 16)
    val tTitle = 16.sp
    val tBody = 14.sp
    val tSmall = 12.sp
    val tTiny = 11.sp
}

/// The desktop's own font files, weight for weight (crates/rf-app/assets/fonts), the same bytes the program ships:
/// IBM Plex Sans for the Latin text and IBM Plex Sans Arabic for the Arabic one. Neither is the phone's own font.
val PlexLatin = FontFamily(
    Font(R.font.ibm_plex_sans_regular, FontWeight.Normal),
    Font(R.font.ibm_plex_sans_medium, FontWeight.Medium),
    Font(R.font.ibm_plex_sans_semibold, FontWeight.SemiBold),
    Font(R.font.ibm_plex_sans_bold, FontWeight.Bold),
)

val PlexArabic = FontFamily(
    Font(R.font.ibm_plex_sans_arabic_regular, FontWeight.Normal),
    Font(R.font.ibm_plex_sans_arabic_medium, FontWeight.Medium),
    Font(R.font.ibm_plex_sans_arabic_semibold, FontWeight.SemiBold),
    Font(R.font.ibm_plex_sans_arabic_bold, FontWeight.Bold),
)

/// The family the text is drawn with: the Arabic Plex when the phone reads Arabic, the Latin one otherwise. A Latin Plex has no
/// Arabic letters at all, so without this the system font would draw every Arabic word.
@Composable
fun plex(): FontFamily {
    val locales = LocalConfiguration.current.locales
    val language = if (locales.isEmpty) "" else locales[0].language
    return if (language == "ar" || language == "fa" || language == "he") PlexArabic else PlexLatin
}
