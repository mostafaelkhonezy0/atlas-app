package app.freezer

import android.content.Context
import android.content.res.Configuration
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import app.freezer.ui.FreezerApp
import app.freezer.ui.Store
import java.util.Locale

class MainActivity : ComponentActivity() {
    /// The language chosen in settings, before anything is drawn: the app is built in it, the way the desktop is built in the
    /// language of its own settings. Nothing chosen leaves the phone's own language alone.
    override fun attachBaseContext(newBase: Context) {
        val language = Store.language(newBase)
        if (language.isEmpty()) {
            super.attachBaseContext(newBase)
            return
        }
        val config = Configuration(newBase.resources.configuration)
        config.setLocale(Locale(language))
        config.setLayoutDirection(Locale(language))
        super.attachBaseContext(newBase.createConfigurationContext(config))
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        setContent { FreezerApp() }
    }
}
