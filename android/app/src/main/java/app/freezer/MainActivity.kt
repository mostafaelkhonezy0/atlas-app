package app.freezer

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import app.freezer.ui.FreezerApp
import app.freezer.ui.Store

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        // a folder's code handed to the app on the command line (the build's own picture uses it): the same thing as
        // typing it into the pairing window, kept where the app keeps it
        intent?.getStringExtra("code")?.takeIf { it.isNotEmpty() }?.let { Store.setCode(this, it) }
        setContent { FreezerApp() }
    }
}
