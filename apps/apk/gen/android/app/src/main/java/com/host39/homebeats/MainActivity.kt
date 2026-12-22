package com.host39.homebeats

import android.content.Intent
import android.os.Build
import android.os.Bundle
import android.os.Environment
import android.system.Os
import android.view.View
import android.webkit.JavascriptInterface
import android.webkit.WebView
import androidx.activity.enableEdgeToEdge
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat
import java.io.File
import org.json.JSONObject

class MainActivity : TauriActivity() {
  private var page: WebView? = null
  private val onCommand = { command: String, position: Long ->
    val detail = JSONObject().put("command", command).put("position", position)
    val event = "new CustomEvent('homebeats:playback', { detail: $detail })"
    page?.evaluateJavascript("dispatchEvent($event)", null)
    Unit
  }

  override fun onCreate(savedInstanceState: Bundle?) {
    chooseFolders()
    enableEdgeToEdge()
    super.onCreate(savedInstanceState)
    // Keeps the page between the bars and above the keyboard.
    ViewCompat.setOnApplyWindowInsetsListener(findViewById<View>(android.R.id.content)) { view, insets ->
      val bars = insets.getInsets(
        WindowInsetsCompat.Type.systemBars() or
          WindowInsetsCompat.Type.displayCutout() or
          WindowInsetsCompat.Type.ime()
      )
      view.setPadding(bars.left, bars.top, bars.right, bars.bottom)
      WindowInsetsCompat.CONSUMED
    }
  }

  /** `src/lib.rs` reads them. File managers and other players see the music without a permission. */
  private fun chooseFolders() {
    @Suppress("DEPRECATION")
    val music = externalMediaDirs.firstOrNull() ?: File(filesDir, "music")
    val downloads = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
      Environment.getExternalStoragePublicDirectory(Environment.DIRECTORY_DOWNLOADS)
    } else {
      // Android 10 and older ask for a permission to write there.
      File(music.parentFile, "Downloads")
    }
    Os.setenv("HOMEBEATS_MUSIC", music.path, true)
    Os.setenv("HOMEBEATS_DOWNLOADS", downloads.path, true)
  }

  override fun onWebViewCreate(webView: WebView) {
    super.onWebViewCreate(webView)
    page = webView
    webView.addJavascriptInterface(Player(), "homebeatsPlayback")
    PlaybackService.onCommand = onCommand
  }

  override fun onPause() {
    super.onPause()
    // Tauri pauses the web view, which would stop the music when the screen goes off.
    page?.onResume()
  }

  override fun onDestroy() {
    // A new activity may have taken over already.
    if (PlaybackService.onCommand === onCommand) {
      PlaybackService.onCommand = null
      stopService(Intent(this, PlaybackService::class.java))
    }
    super.onDestroy()
  }

  /** What `apps/web/src/player/playback.ts` calls. */
  inner class Player {
    @JavascriptInterface
    fun show(text: String) {
      val playback = Playback.read(text)
      runOnUiThread { PlaybackService.show(this@MainActivity, playback) }
    }
  }
}
