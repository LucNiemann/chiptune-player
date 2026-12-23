// Chiptune Player (programa para Android) — pastas e arquivos pelo seletor do Android (Storage Access Framework).
// A versão da Play Store não pede acesso a todos os arquivos: a pessoa escolhe a pasta (ou os arquivos) e o Android
// libera só aquilo; a liberação fica guardada. A interface usa window.RgSaf (ui-extra/rg-programa.js).
// Copyright (C) 2026 Luc Niemann — https://github.com/LucNiemann/chiptune-player
// SPDX-License-Identifier: GPL-3.0-or-later
package io.github.lucniemann.chiptuneplayer

import android.content.Intent
import android.net.Uri
import android.provider.DocumentsContract
import android.provider.OpenableColumns
import android.util.Base64
import android.webkit.JavascriptInterface
import org.json.JSONArray
import org.json.JSONObject

class Arquivos(private val tela: MainActivity) {
  // "saf:pasta|documento" (os dois codificados); arquivo escolhido sozinho: "saf:|uri"
  private fun caminho(arvore: String, doc: String) = "saf:" + Uri.encode(arvore) + "|" + Uri.encode(doc)
  private fun abre(c: String): Pair<String, String>? {
    if (!c.startsWith("saf:")) return null
    val p = c.substring(4).split("|"); if (p.size != 2) return null
    return Pair(Uri.decode(p[0]), Uri.decode(p[1]))
  }
  private fun manda(a: JSONArray) { tela.runOnUiThread { tela.web()?.evaluateJavascript("window.rgSafEscolhido&&window.rgSafEscolhido($a)", null) } }
  fun nada() = manda(JSONArray())
  // aparelho sem o seletor do Android: a interface mostra a lista dela
  fun semSeletor() { tela.runOnUiThread { tela.web()?.evaluateJavascript("window.rgSafEscolhido&&window.rgSafEscolhido('sem')", null) } }
  private fun guarda(u: Uri) { try { tela.contentResolver.takePersistableUriPermission(u, Intent.FLAG_GRANT_READ_URI_PERMISSION) } catch (e: Exception) { } }
  private fun nome(u: Uri): String {
    try {
      tela.contentResolver.query(u, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use { c -> if (c.moveToFirst()) { val n = c.getString(0); if (n != null) return n } }
    } catch (e: Exception) { }
    return u.lastPathSegment?.substringAfterLast('/')?.substringAfterLast(':') ?: "arquivo"
  }

  fun escolheuPasta(u: Uri?) {
    if (u == null) { nada(); return }
    guarda(u)
    val doc = DocumentsContract.getTreeDocumentId(u)
    val n = nome(DocumentsContract.buildDocumentUriUsingTree(u, doc))
    manda(JSONArray().put(JSONObject().put("c", caminho(u.toString(), doc)).put("n", n).put("d", true)))
  }
  fun escolheuArquivos(l: List<Uri>) {
    val a = JSONArray()
    for (u in l) { guarda(u); a.put(JSONObject().put("c", caminho("", u.toString())).put("n", nome(u)).put("d", false)) }
    manda(a)
  }

  @JavascriptInterface fun escolherPasta() { tela.abrePasta() }
  @JavascriptInterface fun escolherArquivos() { tela.abreArquivos() }

  // conteúdo de uma pasta (uma camada): [{c: caminho, n: nome, d: é pasta}]; vazio = sem acesso
  @JavascriptInterface fun listar(c: String): String {
    val (arv, doc) = abre(c) ?: return ""
    try {
      val a = ArrayList<JSONObject>()
      val cols = arrayOf(DocumentsContract.Document.COLUMN_DOCUMENT_ID, DocumentsContract.Document.COLUMN_DISPLAY_NAME, DocumentsContract.Document.COLUMN_MIME_TYPE)
      val cur = tela.contentResolver.query(DocumentsContract.buildChildDocumentsUriUsingTree(Uri.parse(arv), doc), cols, null, null, null) ?: return ""
      cur.use {
        while (it.moveToNext()) {
          val n = it.getString(1) ?: continue
          if (n.startsWith(".")) continue
          a.add(JSONObject().put("c", caminho(arv, it.getString(0))).put("n", n).put("d", it.getString(2) == DocumentsContract.Document.MIME_TYPE_DIR))
        }
      }
      a.sortWith(compareBy<JSONObject> { !it.getBoolean("d") }.thenBy { it.getString("n").lowercase() })
      val r = JSONArray(); a.forEach { r.put(it) }
      return r.toString()
    } catch (e: Exception) { return "" }
  }

  // bytes do arquivo em base64, com um "b" na frente (arquivo vazio não é erro); vazio = sem acesso
  @JavascriptInterface fun ler(c: String): String {
    val (arv, doc) = abre(c) ?: return ""
    return try {
      val u = if (arv.isEmpty()) Uri.parse(doc) else DocumentsContract.buildDocumentUriUsingTree(Uri.parse(arv), doc)
      tela.contentResolver.openInputStream(u)?.use { "b" + Base64.encodeToString(it.readBytes(), Base64.NO_WRAP) } ?: ""
    } catch (e: Exception) { "" }
  }
}
