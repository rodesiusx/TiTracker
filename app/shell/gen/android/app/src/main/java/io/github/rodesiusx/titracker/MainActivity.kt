package io.github.rodesiusx.titracker

import android.Manifest
import android.content.Intent
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.ColorFilter
import android.graphics.Paint
import android.graphics.PixelFormat
import android.graphics.drawable.Drawable
import android.os.Build
import android.os.Bundle
import android.provider.Settings
import android.view.View
import android.webkit.JavascriptInterface
import android.webkit.WebView
import androidx.activity.enableEdgeToEdge
import androidx.core.app.ActivityCompat
import androidx.core.view.ViewCompat
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat.CONSUMED
import androidx.core.view.WindowInsetsCompat.Type

class MainActivity : TauriActivity() {
  /** The item of the notification that opened the app. The page takes it once. */
  @Volatile private var opened = ""
  private val content get() = findViewById<View>(android.R.id.content)

  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    super.onCreate(savedInstanceState)
    // Not again when the app comes back from the list of recent apps.
    if (savedInstanceState == null && intent.flags and Intent.FLAG_ACTIVITY_LAUNCHED_FROM_HISTORY == 0) keep(intent)
    // Keeps the app between the bars of the phone, and above its keyboard.
    ViewCompat.setOnApplyWindowInsetsListener(content) { view, insets ->
      val i = insets.getInsets(Type.systemBars() or Type.displayCutout() or Type.ime())
      view.setPadding(i.left, i.top, i.right, i.bottom)
      CONSUMED
    }
  }

  override fun onNewIntent(intent: Intent) {
    super.onNewIntent(intent)
    keep(intent)
  }

  private fun keep(intent: Intent) {
    intent.getStringExtra("open")?.let { opened = it }
  }

  override fun onWebViewCreate(webView: WebView) {
    webView.addJavascriptInterface(Phone(), "Phone")
  }

  /** What the page asks of the phone. */
  inner class Phone {
    @JavascriptInterface
    fun plan(plan: String) = Notices.plan(applicationContext, plan)

    @JavascriptInterface
    fun allowed() = Notices.allowed(applicationContext)

    @JavascriptInterface
    fun opened(): String = opened.also { opened = "" }

    /** Android asks the user. It may not ask twice, so the next time its settings open. */
    @JavascriptInterface
    fun allow() = runOnUiThread {
      if (Build.VERSION.SDK_INT >= 33 && !getPreferences(MODE_PRIVATE).getBoolean("asked", false)) {
        getPreferences(MODE_PRIVATE).edit().putBoolean("asked", true).apply()
        ActivityCompat.requestPermissions(this@MainActivity, arrayOf(Manifest.permission.POST_NOTIFICATIONS), 1)
      } else if (Build.VERSION.SDK_INT >= 26) {
        startActivity(Intent(Settings.ACTION_APP_NOTIFICATION_SETTINGS).putExtra(Settings.EXTRA_APP_PACKAGE, packageName))
      } else {
        startActivity(Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, android.net.Uri.fromParts("package", packageName, null)))
      }
    }

    /** The colours for the bars around the page. */
    @JavascriptInterface
    fun paint(top: String, bottom: String, dark: Boolean) = runOnUiThread {
      content.background = Halves(Color.parseColor(top), Color.parseColor(bottom))
      WindowCompat.getInsetsController(window, content).run {
        isAppearanceLightStatusBars = !dark
        isAppearanceLightNavigationBars = Color.luminance(Color.parseColor(bottom)) > 0.5
      }
    }
  }

  private class Halves(private val top: Int, private val bottom: Int) : Drawable() {
    private val paint = Paint()
    override fun draw(canvas: Canvas) {
      val b = bounds
      val middle = b.exactCenterY()
      paint.color = top
      canvas.drawRect(b.left.toFloat(), b.top.toFloat(), b.right.toFloat(), middle, paint)
      paint.color = bottom
      canvas.drawRect(b.left.toFloat(), middle, b.right.toFloat(), b.bottom.toFloat(), paint)
    }
    override fun setAlpha(alpha: Int) {}
    override fun setColorFilter(filter: ColorFilter?) {}
    @Deprecated("Deprecated in Java")
    override fun getOpacity() = PixelFormat.OPAQUE
  }
}
