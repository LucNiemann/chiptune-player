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
import android.speech.RecognizerIntent
import android.view.View
import android.view.ViewGroup
import android.webkit.JavascriptInterface
import android.webkit.WebView
import androidx.activity.result.contract.ActivityResultContracts
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat
import org.json.JSONArray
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

  // seletor do Android (Arquivos.kt): arquivos nas duas versões; pastas só na da Play Store
  private val arquivos = Arquivos(this)
  private val pedePasta = registerForActivityResult(ActivityResultContracts.OpenDocumentTree()) { u -> arquivos.escolheuPasta(u) }
  private val pedeArquivos = registerForActivityResult(ActivityResultContracts.OpenMultipleDocuments()) { l -> arquivos.escolheuArquivos(l) }
  // busca por voz: a janela de voz do próprio Android (quem ouve é o serviço de voz do aparelho, normalmente o do Google).
  // O programa não pede nem usa a permissão de microfone. As dicas são os nomes dos jogos do acervo.
  private val pedeVoz = registerForActivityResult(ActivityResultContracts.StartActivityForResult()) { r ->
    val l = if (r.resultCode == RESULT_OK) r.data?.getStringArrayListExtra(RecognizerIntent.EXTRA_RESULTS) else null
    vozPronta(if (l == null) "null" else JSONArray(l).toString())
  }
  private fun vozPronta(js: String) { web()?.evaluateJavascript("window.rgVozResultado&&window.rgVozResultado($js)", null) }
  inner class Voz {
    @JavascriptInterface fun ouvir(lingua: String, dicas: String) {
      runOnUiThread {
        val outra = if (lingua.startsWith("pt")) "en-US" else "pt-BR"
        val i = Intent(RecognizerIntent.ACTION_RECOGNIZE_SPEECH)
          .putExtra(RecognizerIntent.EXTRA_LANGUAGE_MODEL, RecognizerIntent.LANGUAGE_MODEL_WEB_SEARCH)
          .putExtra(RecognizerIntent.EXTRA_LANGUAGE, lingua)
          .putExtra("android.speech.extra.EXTRA_ADDITIONAL_LANGUAGES", arrayOf(outra))
          .putExtra(RecognizerIntent.EXTRA_MAX_RESULTS, 8)
        if (Build.VERSION.SDK_INT >= 33) try {
          val a = JSONArray(dicas); val l = ArrayList<String>(); for (k in 0 until a.length()) l.add(a.getString(k))
          i.putStringArrayListExtra(RecognizerIntent.EXTRA_BIASING_STRINGS, l)
        } catch (e: Exception) { }
        try { pedeVoz.launch(i) } catch (e: Exception) { vozPronta("'sem'") }
      }
    }
  }
  fun abrePasta() { runOnUiThread { try { pedePasta.launch(null) } catch (e: Exception) { arquivos.nada() } } }
  fun abreArquivos() { runOnUiThread { try { pedeArquivos.launch(arrayOf("*/*")) } catch (e: Exception) { arquivos.semSeletor() } } }
  override fun onWebViewCreate(webView: WebView) {
    super.onWebViewCreate(webView)
    webView.addJavascriptInterface(arquivos, "RgSaf")   // antes de a página carregar
    webView.addJavascriptInterface(Voz(), "RgVozAndroid")
  }
  private fun declara(p: String): Boolean = try {
    packageManager.getPackageInfo(packageName, android.content.pm.PackageManager.GET_PERMISSIONS).requestedPermissions?.contains(p) == true
  } catch (e: Exception) { false }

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
    // o serviço só entra quando a primeira música toca (TocandoService.atualizar)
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
      if (!declara("android.permission.MANAGE_EXTERNAL_STORAGE")) return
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
