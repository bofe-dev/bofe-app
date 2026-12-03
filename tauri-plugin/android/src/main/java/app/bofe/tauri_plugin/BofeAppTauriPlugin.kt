package app.bofe.tauri_plugin

import android.app.Activity
import android.webkit.WebView
import androidx.appcompat.app.AppCompatActivity
import androidx.core.view.WindowCompat
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.Plugin

@InvokeArg
class SetLightStatusBarArgs {
    var light: Boolean = true
}

@TauriPlugin
class BofeAppTauriPlugin(activity: Activity) : Plugin(activity) {
    private var currentActivity: Activity = activity

    // Bofe's UI is always dark, so the status bar uses light (white) icons by default.
    private var lightStatusBar: Boolean = false

    override fun load(webView: WebView) {
        applyAppearance()
    }

    override fun onResume(activity: AppCompatActivity) {
        currentActivity = activity
        applyAppearance()
    }

    @Command
    fun setLightStatusBar(invoke: Invoke) {
        val args = invoke.parseArgs(SetLightStatusBarArgs::class.java)
        lightStatusBar = args.light
        applyAppearance()
        invoke.resolve()
    }

    private fun applyAppearance() {
        val window = currentActivity.window
        WindowCompat.getInsetsController(window, window.decorView).isAppearanceLightStatusBars = lightStatusBar
    }
}
