package app.freezer.ui

import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Shapes
import androidx.compose.material3.Typography
import androidx.compose.material3.darkColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.Font
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import app.freezer.R

// The same four greys the Windows build uses, and the snowflake blue as the only colour.
val FreezerBg = Color(0xFF1F2125)
val FreezerSurface = Color(0xFF2C2E33)
val FreezerLine = Color(0xFF3A3D44)
val FreezerText = Color(0xFFF4F6F8)
val FreezerMuted = Color(0xFF9AA2AC)
val FreezerBlue = Color(0xFF2F9BF5)
val FreezerBlueLight = Color(0xFF8FDAFF)

val Plex = FontFamily(
    Font(R.font.ibm_plex_sans_regular, FontWeight.Normal),
    Font(R.font.ibm_plex_sans_medium, FontWeight.Medium),
    Font(R.font.ibm_plex_sans_bold, FontWeight.Bold),
)

private val FreezerColors = darkColorScheme(
    primary = FreezerBlue,
    onPrimary = Color(0xFF0B0D10),
    background = FreezerBg,
    onBackground = FreezerText,
    surface = FreezerSurface,
    onSurface = FreezerText,
    surfaceVariant = FreezerSurface,
    onSurfaceVariant = FreezerMuted,
    outline = FreezerLine,
)

/// Every slot of the type scale in IBM Plex Sans, so no text falls back to the phone's own font: the Windows build embeds the
/// same family, and the two must read as one program.
private val PlexTypography: Typography = Typography().run {
    copy(
        displayLarge = displayLarge.copy(fontFamily = Plex),
        displayMedium = displayMedium.copy(fontFamily = Plex),
        displaySmall = displaySmall.copy(fontFamily = Plex),
        headlineLarge = headlineLarge.copy(fontFamily = Plex),
        headlineMedium = headlineMedium.copy(fontFamily = Plex),
        headlineSmall = headlineSmall.copy(fontFamily = Plex),
        titleLarge = TextStyle(fontFamily = Plex, fontWeight = FontWeight.Bold, fontSize = 26.sp, letterSpacing = (-0.3).sp),
        titleMedium = TextStyle(fontFamily = Plex, fontWeight = FontWeight.Medium, fontSize = 17.sp),
        titleSmall = titleSmall.copy(fontFamily = Plex),
        bodyLarge = bodyLarge.copy(fontFamily = Plex),
        bodyMedium = TextStyle(fontFamily = Plex, fontWeight = FontWeight.Normal, fontSize = 14.sp, lineHeight = 20.sp),
        bodySmall = TextStyle(fontFamily = Plex, fontWeight = FontWeight.Normal, fontSize = 12.sp, lineHeight = 17.sp),
        labelLarge = TextStyle(fontFamily = Plex, fontWeight = FontWeight.Medium, fontSize = 15.sp),
        labelMedium = labelMedium.copy(fontFamily = Plex),
        labelSmall = labelSmall.copy(fontFamily = Plex),
    )
}

@Composable
fun FreezerTheme(content: @Composable () -> Unit) {
    MaterialTheme(
        colorScheme = FreezerColors,
        typography = PlexTypography,
        shapes = Shapes(
            extraSmall = RoundedCornerShape(6.dp),
            small = RoundedCornerShape(10.dp),
            medium = RoundedCornerShape(14.dp),
            large = RoundedCornerShape(18.dp),
        ),
        content = content,
    )
}
