package app.freezer.ui

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.text.font.Font
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import app.freezer.R

/// The four appearances the desktop's own settings page offers (crates/rf-app/src/settings.rs, ThemePref): the phone's setting,
/// light, dark and black for OLED. The phone keeps the same four, in the same order, with the desktop's own words.
enum class ThemeMode { System, Light, Dark, Black }

// The desktop's own tokens, copied number for number: crates/rf-app/src/theme.rs (Palette::dark, light, black) for the colours and
// crates/rf-ui/src/tokens.rs for the corners and the pixel ladder. Nothing here is invented and nothing is Material's.
object Atlas {
    /// The appearance chosen in settings; the phone's own when it is System.
    var mode by mutableStateOf(ThemeMode.Dark)

    /// The appearance actually drawn: System resolves to the phone's light or dark, and the tokens below follow this.
    var resolved by mutableStateOf(ThemeMode.Dark)

    private val onBlack: Boolean get() = resolved == ThemeMode.Black
    private val onDark: Boolean get() = resolved != ThemeMode.Light

    // ---- colour
    val bg: Color get() = when { onBlack -> Color(0xFF000000); onDark -> Color(0xFF16161A); else -> Color(0xFFF3F3F3) }
    val sidebar: Color get() = when { onBlack -> Color(0xFF000000); onDark -> Color(0xFF1A1A1F); else -> Color(0xFFFAFAFA) }
    val surface: Color get() = when { onBlack -> Color(0xFF141414); onDark -> Color(0xFF1F1F24); else -> Color(0xFFFFFFFF) }
    val hover: Color get() = when { onBlack -> Color(0xFF1A1A1A); onDark -> Color(0xFF23232A); else -> Color(0xFFEDEDED) }
    val pressed: Color get() = when { onBlack -> Color(0xFF242424); onDark -> Color(0xFF2A2A32); else -> Color(0xFFE8E8E8) }
    val border: Color get() = when { onBlack -> Color(0xFF2E2E2E); onDark -> Color(0xFF34343C); else -> Color(0xFFCCCCCC) }
    val text: Color get() = when { onBlack -> Color(0xFFFFFFFF); onDark -> Color(0xFFF2F0EC); else -> Color(0xE6000000) }
    val secondary: Color get() = when { onBlack -> Color(0xB8FFFFFF); onDark -> Color(0xFFB6B2AC); else -> Color(0x9E000000) }
    val tertiary: Color get() = when { onBlack -> Color(0x80FFFFFF); onDark -> Color(0xFF8A8680); else -> Color(0x73000000) }
    /// The theme's own ink: white in the dark and black themes, black in the light one - and the mark on it is the theme's page.
    val accent: Color get() = if (onDark) Color(0xFFFFFFFF) else Color(0xFF000000)
    val onAccent: Color get() = when { onBlack -> Color(0xFF000000); onDark -> Color(0xFF16161A); else -> Color(0xFFFFFFFF) }
    val danger: Color get() = if (onDark) Color(0xFFFF9A8F) else Color(0xFFC42B1C)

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
