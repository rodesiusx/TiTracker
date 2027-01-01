package io.github.rodesiusx.titracker

import android.os.Bundle
import android.view.View
import androidx.activity.enableEdgeToEdge
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat.CONSUMED
import androidx.core.view.WindowInsetsCompat.Type

class MainActivity : TauriActivity() {
  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    super.onCreate(savedInstanceState)
    // Keeps the app between the bars of the phone, and above its keyboard.
    ViewCompat.setOnApplyWindowInsetsListener(findViewById<View>(android.R.id.content)) { view, insets ->
      val i = insets.getInsets(Type.systemBars() or Type.displayCutout() or Type.ime())
      view.setPadding(i.left, i.top, i.right, i.bottom)
      CONSUMED
    }
  }
}
