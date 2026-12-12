package app.bofe.tauri_plugin

import android.app.Activity
import android.app.DownloadManager
import android.content.Context
import android.net.Uri
import android.os.Build
import android.os.Environment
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

@InvokeArg
class DownloadArgs {
    var url: String = ""
    var fileName: String = ""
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

    @Command
    fun download(invoke: Invoke) {
        val args = invoke.parseArgs(DownloadArgs::class.java)
        val fileName = args.fileName.substringAfterLast('/').substringAfterLast('\\')

        if (fileName.isEmpty()) {
            invoke.reject("Invalid file name")
            return
        }

        try {
            val request = DownloadManager.Request(Uri.parse(args.url))
                .setTitle(fileName)
                .setNotificationVisibility(DownloadManager.Request.VISIBILITY_VISIBLE_NOTIFY_COMPLETED)

            // Android 10 and newer can write to the public Downloads folder directly. Older
            // versions use DownloadManager's default destination, which is the same folder,
            // named after the response's Content-Disposition header.
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
                request.setDestinationInExternalPublicDir(Environment.DIRECTORY_DOWNLOADS, fileName)
            }

            val downloadManager = currentActivity.getSystemService(Context.DOWNLOAD_SERVICE) as DownloadManager
            downloadManager.enqueue(request)
            invoke.resolve()
        } catch (error: Exception) {
            invoke.reject(error.message ?: "Could not start the download", error)
        }
    }

    private fun applyAppearance() {
        val window = currentActivity.window
        WindowCompat.getInsetsController(window, window.decorView).isAppearanceLightStatusBars = lightStatusBar
    }
}
