// Chiptune Player (programa para Android)
// Copyright (C) 2026 Luc Niemann — https://github.com/LucNiemann/chiptune-player
// SPDX-License-Identifier: GPL-3.0-or-later
package io.github.lucniemann.chiptuneplayer

import android.content.Intent
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.Environment
import android.os.Handler
import android.os.Looper
import android.provider.Settings
import android.view.View
import android.view.ViewGroup
import android.webkit.WebView
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat
import org.json.JSONObject

class MainActivity : TauriActivity() {
  companion object {
    var atual: MainActivity? = null
    // botões da notificação / tela de bloqueio / fone bluetooth → o Chiptune Player (play, pause, next, prev)
    fun acao(a: String) { atual?.let { m -> m.runOnUiThread { m.web()?.evaluateJavascript("window.rgMidiaAcao&&window.rgMidiaAcao('$a')", null) } } }
  }

  private var webView: WebView? = null
  private val laco = Handler(Looper.getMainLooper())
  private var ultimo = ""

  override fun onCreate(savedInstanceState: Bundle?) {
    super.onCreate(savedInstanceState)
    atual = this
    // o Android 15 desenha o programa por baixo da barra do relógio e da barra de navegação:
    // a interface começa abaixo de uma e termina acima da outra
    val raiz = findViewById<View>(android.R.id.content)
    ViewCompat.setOnApplyWindowInsetsListener(raiz) { v, ins ->
      val b = ins.getInsets(WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout() or WindowInsetsCompat.Type.ime())
      v.setPadding(b.left, b.top, b.right, b.bottom)
      WindowInsetsCompat.CONSUMED
    }
    ViewCompat.requestApplyInsets(raiz)
    @Suppress("DEPRECATION")
    run { window.statusBarColor = 0xFF070D07.toInt(); window.navigationBarColor = 0xFF070D07.toInt() }
    // aviso de "tocando" (Android 13+ pede permissão) e o serviço que mantém o som com a tela apagada
    if (Build.VERSION.SDK_INT >= 33) requestPermissions(arrayOf("android.permission.POST_NOTIFICATIONS"), 1)
    val i = Intent(this, TocandoService::class.java)
    if (Build.VERSION.SDK_INT >= 26) startForegroundService(i) else startService(i)
    laco.postDelayed(object : Runnable { override fun run() { conversa(); laco.postDelayed(this, 1000) } }, 2000)
  }

  fun web(): WebView? {
    if (webView == null) webView = acha(window.decorView)
    return webView
  }

  private fun acha(v: View): WebView? {
    if (v is WebView) return v
    if (v is ViewGroup) for (k in 0 until v.childCount) { val w = acha(v.getChildAt(k)); if (w != null) return w }
    return null
  }

  // a interface deixa pedidos numa fila (rgAndroidFila): o que está tocando e "liberar acesso aos arquivos"
  private fun conversa() {
    val w = web() ?: return
    w.evaluateJavascript("(window.rgAndroidFila&&window.rgAndroidFila())||''") { r ->
      try {
        if (r == null || r == "null" || r.length < 3) return@evaluateJavascript
        val o = JSONObject(JSONObject("{\"v\":$r}").getString("v"))
        val ps = o.optJSONArray("pedidos")
        if (ps != null) for (k in 0 until ps.length()) if (ps.getString(k) == "acesso_arquivos") pedirAcessoArquivos()
        val ps2 = o.optJSONObject("pos")
        if (ps2 != null) TocandoService.posicao(ps2.optLong("pos"), ps2.optLong("dur"))
        val m = o.optJSONObject("midia")
        if (m != null) {
          val chave = m.toString()
          if (chave != ultimo) {
            ultimo = chave
            TocandoService.atualizar(this, m.optString("title"), m.optString("artist"), m.optString("album"), m.optBoolean("playing"))
          }
        }
      } catch (e: Exception) { }
    }
  }

  private fun pedirAcessoArquivos() {
    if (Build.VERSION.SDK_INT >= 30) {
      if (Environment.isExternalStorageManager()) return
      try { startActivity(Intent(Settings.ACTION_MANAGE_APP_ALL_FILES_ACCESS_PERMISSION, Uri.parse("package:$packageName"))) }
      catch (e: Exception) { startActivity(Intent(Settings.ACTION_MANAGE_ALL_FILES_ACCESS_PERMISSION)) }
    } else {
      requestPermissions(arrayOf("android.permission.READ_EXTERNAL_STORAGE", "android.permission.WRITE_EXTERNAL_STORAGE"), 2)
    }
  }

  // com a tela apagada ou outro programa na frente, a interface continua acordada:
  // é ela que passa para a próxima música no fim de cada faixa
  override fun onPause() {
    super.onPause()
    web()?.let { it.onResume(); it.resumeTimers() }
  }

  override fun onDestroy() {
    laco.removeCallbacksAndMessages(null)
    if (atual === this) atual = null
    stopService(Intent(this, TocandoService::class.java))
    super.onDestroy()
  }
}
