package io.github.rodesiusx.titracker

import android.graphics.Canvas
import android.graphics.Color
import android.graphics.ColorFilter
import android.graphics.Paint
import android.graphics.PixelFormat
import android.graphics.drawable.Drawable
import android.os.Bundle
import android.view.View
import android.webkit.JavascriptInterface
import android.webkit.WebView
import androidx.activity.enableEdgeToEdge
import androidx.core.view.ViewCompat
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat.CONSUMED
import androidx.core.view.WindowInsetsCompat.Type

class MainActivity : TauriActivity() {
  private val content get() = findViewById<View>(android.R.id.content)

  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    super.onCreate(savedInstanceState)
    // Keeps the app between the bars of the phone, and above its keyboard.
    ViewCompat.setOnApplyWindowInsetsListener(content) { view, insets ->
      val i = insets.getInsets(Type.systemBars() or Type.displayCutout() or Type.ime())
      view.setPadding(i.left, i.top, i.right, i.bottom)
      CONSUMED
    }
  }

  override fun onWebViewCreate(webView: WebView) {
    webView.addJavascriptInterface(Bars(), "Bars")
  }

  /** The page gives its colours to the bars around it. */
  inner class Bars {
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
