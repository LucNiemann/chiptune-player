// Chiptune Player (programa para Android) — serviço em primeiro plano: o Android não fecha o programa nem corta o
// som quando a tela apaga. Mostra a música na notificação e na tela de bloqueio, com anterior / tocar-pausar / próxima
// (também os botões do fone Bluetooth). A capa é a mesma animação do site (o chip com as notas subindo, 12 quadros
// trocados a cada 0,25 s): no Android 13+ ela vira o fundo animado do player da barra de notificação, junto com a
// barra de tempo (dá para arrastar).
// Copyright (C) 2026 Luc Niemann — https://github.com/LucNiemann/chiptune-player
// SPDX-License-Identifier: GPL-3.0-or-later
package io.github.lucniemann.chiptuneplayer

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.drawable.Icon
import android.media.MediaMetadata
import android.media.session.MediaSession
import android.media.session.PlaybackState
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.os.SystemClock
import android.os.IBinder
import android.os.PowerManager

class TocandoService : Service() {
  companion object {
    var titulo = "Chiptune Player"; var artista = ""; var album = ""; var tocando = false
    var posMs = 0L; var durMs = 0L; var posEm = 0L
    var servico: TocandoService? = null
    // posição e duração da música (a interface manda a cada segundo): só avisa o sistema quando muda de verdade
    // (avançou a barra, trocou de música), o resto ele mesmo calcula pelo relógio
    fun posicao(p: Long, d: Long) {
      val previsto = if (tocando) posMs + (SystemClock.elapsedRealtime() - posEm) else posMs
      val mudouDur = d != durMs
      if (!mudouDur && Math.abs(p - previsto) < 1500) return
      posMs = p; durMs = d; posEm = SystemClock.elapsedRealtime()
      servico?.let { s -> s.laco.post { if (mudouDur) s.meta(); s.estado(); if (mudouDur) s.avisa() } }
    }
    fun atualizar(ctx: Context, t: String, a: String, al: String, p: Boolean) {
      if (p != tocando) { posMs = if (tocando) posMs + (SystemClock.elapsedRealtime() - posEm) else posMs; posEm = SystemClock.elapsedRealtime() }
      titulo = if (t.isEmpty()) "Chiptune Player" else t; artista = a; album = al; tocando = p
      // o serviço já está no ar: atualiza direto (com o programa em segundo plano o Android pode recusar um "start")
      val sv = servico
      if (sv != null) { sv.laco.post { sv.meta(); sv.estado(); sv.avisa() }; return }
      val i = Intent(ctx, TocandoService::class.java).setAction("atualizar")
      if (Build.VERSION.SDK_INT >= 26) ctx.startForegroundService(i) else ctx.startService(i)
    }
  }

  private var trava: PowerManager.WakeLock? = null
  private var sessao: MediaSession? = null
  private val canal = "tocando"
  val laco = Handler(Looper.getMainLooper())
  // capa animada: os quadros vêm no APK em assets/rg_chip/1..12.webp, os mesmos art/chip-N.webp do site
  // (em res/ o compilador tirava do APK, por não ver quem usa)
  private var quadros: List<Bitmap>? = null
  private var quadro = 0
  private fun carregaQuadros(): List<Bitmap> {
    quadros?.let { return it }
    val l = (1..12).mapNotNull { i -> try { assets.open("rg_chip/$i.webp").use { BitmapFactory.decodeStream(it) } } catch (e: Exception) { null } }
    quadros = l; return l
  }
  private fun capa(): Bitmap? { val q = carregaQuadros(); return if (q.isEmpty()) null else q[quadro % q.size] }
  fun meta() {
    val s = sessao ?: return
    val b = MediaMetadata.Builder().putString(MediaMetadata.METADATA_KEY_TITLE, titulo)
      .putString(MediaMetadata.METADATA_KEY_ARTIST, artista).putString(MediaMetadata.METADATA_KEY_ALBUM, album)
    if (durMs > 0) b.putLong(MediaMetadata.METADATA_KEY_DURATION, durMs)
    capa()?.let { b.putBitmap(MediaMetadata.METADATA_KEY_ART, it); b.putBitmap(MediaMetadata.METADATA_KEY_ALBUM_ART, it) }
    s.setMetadata(b.build())
  }
  fun estado() {
    val s = sessao ?: return
    // sempre com a posição de agora: a cada notificação reenviada (a capa animada manda 4 por segundo) o cartão do Android
    // recomeça a barra pela posição gravada aqui; com a do começo da música, ela voltava ao início sem parar
    if (tocando) {
      val agora = SystemClock.elapsedRealtime()
      posMs += agora - posEm; if (durMs in 1 until posMs) posMs = durMs
      posEm = agora
    }
    s.setPlaybackState(PlaybackState.Builder()
      .setActions(PlaybackState.ACTION_PLAY or PlaybackState.ACTION_PAUSE or PlaybackState.ACTION_PLAY_PAUSE or PlaybackState.ACTION_SKIP_TO_NEXT or PlaybackState.ACTION_SKIP_TO_PREVIOUS or PlaybackState.ACTION_SEEK_TO)
      .setState(if (tocando) PlaybackState.STATE_PLAYING else PlaybackState.STATE_PAUSED,
        if (durMs > 0) posMs else PlaybackState.PLAYBACK_POSITION_UNKNOWN, if (tocando) 1f else 0f, posEm).build())
  }
  // o cartão da barra de notificação só relê a capa e a duração quando a notificação é mandada de novo
  fun avisa() {
    if (sessao == null) return
    try { (getSystemService(NOTIFICATION_SERVICE) as NotificationManager).notify(1, aviso()) } catch (e: Exception) { }
  }
  // troca o quadro da capa a cada 0,25 s, só tocando e com a tela acesa (tela apagada: ninguém vê, não gasta bateria)
  private val anima = object : Runnable {
    override fun run() {
      val tela = (getSystemService(POWER_SERVICE) as PowerManager).isInteractive
      if (tocando && tela && sessao != null) { quadro = (quadro + 1) % 12; estado(); meta(); avisa() }
      laco.postDelayed(this, 250)
    }
  }

  override fun onBind(intent: Intent?): IBinder? = null

  private fun pi(a: String, cod: Int): PendingIntent =
    PendingIntent.getService(this, cod, Intent(this, TocandoService::class.java).setAction(a), PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)

  private fun aviso(): Notification {
    val abrir = PendingIntent.getActivity(this, 0, Intent(this, MainActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_SINGLE_TOP),
      PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)
    @Suppress("DEPRECATION")
    val b = if (Build.VERSION.SDK_INT >= 26) Notification.Builder(this, canal) else Notification.Builder(this)
    fun acaoN(ico: Int, txt: String, a: String, cod: Int) = Notification.Action.Builder(Icon.createWithResource(this, ico), txt, pi(a, cod)).build()
    return b.setContentTitle(titulo).setContentText(if (artista.isEmpty()) album else artista)
      .setSmallIcon(applicationInfo.icon).setContentIntent(abrir).setOngoing(true).setShowWhen(false)
      .also { nb -> capa()?.let { nb.setLargeIcon(it) } }.setOnlyAlertOnce(true)
      .setVisibility(Notification.VISIBILITY_PUBLIC)
      .addAction(acaoN(android.R.drawable.ic_media_previous, "Anterior", "prev", 1))
      .addAction(acaoN(if (tocando) android.R.drawable.ic_media_pause else android.R.drawable.ic_media_play, if (tocando) "Pausar" else "Tocar", "toggle", 2))
      .addAction(acaoN(android.R.drawable.ic_media_next, "Próxima", "next", 3))
      .setStyle(Notification.MediaStyle().setMediaSession(sessao!!.sessionToken).setShowActionsInCompactView(0, 1, 2))
      .build()
  }

  override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
    when (intent?.action) {
      "prev" -> MainActivity.acao("prev")
      "next" -> MainActivity.acao("next")
      "toggle" -> MainActivity.acao(if (tocando) "pause" else "play")
    }
    val nm = getSystemService(NOTIFICATION_SERVICE) as NotificationManager
    if (Build.VERSION.SDK_INT >= 26) nm.createNotificationChannel(NotificationChannel(canal, "Tocando", NotificationManager.IMPORTANCE_LOW))
    if (sessao == null) {
      sessao = MediaSession(this, "chiptuneplayer").apply {
        setCallback(object : MediaSession.Callback() {
          override fun onPlay() { MainActivity.acao("play") }
          override fun onPause() { MainActivity.acao("pause") }
          override fun onSkipToNext() { MainActivity.acao("next") }
          override fun onSkipToPrevious() { MainActivity.acao("prev") }
          override fun onStop() { MainActivity.acao("pause") }
          override fun onSeekTo(pos: Long) { posMs = pos; posEm = SystemClock.elapsedRealtime(); estado(); MainActivity.acao("seek:$pos") }
        })
        isActive = true
      }
    }
    if (servico == null) { servico = this; laco.postDelayed(anima, 250) }
    meta(); estado()
    val n = aviso()
    if (Build.VERSION.SDK_INT >= 29) startForeground(1, n, ServiceInfo.FOREGROUND_SERVICE_TYPE_MEDIA_PLAYBACK)
    else startForeground(1, n)
    if (trava == null) {
      trava = (getSystemService(POWER_SERVICE) as PowerManager).newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "chiptuneplayer:som")
      trava?.acquire()
    }
    return START_STICKY
  }

  override fun onDestroy() {
    laco.removeCallbacksAndMessages(null)
    if (servico === this) servico = null
    sessao?.release(); sessao = null
    trava?.let { if (it.isHeld) it.release() }
    trava = null
    super.onDestroy()
  }
}
