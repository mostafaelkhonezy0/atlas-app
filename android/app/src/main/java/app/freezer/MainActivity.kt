package app.freezer

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import app.freezer.ui.FreezerTheme
import app.freezer.ui.SharedFolderScreen

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContent {
            FreezerTheme {
                SharedFolderScreen()
            }
        }
    }
}
