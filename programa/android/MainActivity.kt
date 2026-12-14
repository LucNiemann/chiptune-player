// Chiptune Player (programa para Android)
// Copyright (C) 2026 Luc Niemann — https://github.com/LucNiemann/chiptune-player
// SPDX-License-Identifier: GPL-3.0-or-later
package io.github.lucniemann.chiptuneplayer

import android.content.Intent
import android.os.Build
import android.os.Bundle
import android.view.View
import android.view.ViewGroup
import android.webkit.WebView

class MainActivity : TauriActivity() {
  override fun onCreate(savedInstanceState: Bundle?) {
    super.onCreate(savedInstanceState)
    // aviso de "tocando" (Android 13+ pede permissão) e o serviço que mantém o som com a tela apagada
    if (Build.VERSION.SDK_INT >= 33) requestPermissions(arrayOf("android.permission.POST_NOTIFICATIONS"), 1)
    val i = Intent(this, TocandoService::class.java)
    if (Build.VERSION.SDK_INT >= 26) startForegroundService(i) else startService(i)
  }

  // com a tela apagada ou outro programa na frente, a interface continua acordada:
  // é ela que passa para a próxima música no fim de cada faixa
  override fun onPause() {
    super.onPause()
    manter(window.decorView)
  }

  private fun manter(v: View) {
    if (v is WebView) { v.onResume(); v.resumeTimers(); return }
    if (v is ViewGroup) for (k in 0 until v.childCount) manter(v.getChildAt(k))
  }

  override fun onDestroy() {
    stopService(Intent(this, TocandoService::class.java))
    super.onDestroy()
  }
}
