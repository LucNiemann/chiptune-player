// Chiptune Player (programa para Android) — serviço em primeiro plano: o Android não fecha o programa nem corta o
// som quando a tela apaga. Mostra a música na notificação e na tela de bloqueio, com anterior / tocar-pausar / próxima
// (também os botões do fone Bluetooth).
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
import android.graphics.drawable.Icon
import android.media.MediaMetadata
import android.media.session.MediaSession
import android.media.session.PlaybackState
import android.os.Build
import android.os.IBinder
import android.os.PowerManager

class TocandoService : Service() {
  companion object {
    var titulo = "Chiptune Player"; var artista = ""; var album = ""; var tocando = false
    fun atualizar(ctx: Context, t: String, a: String, al: String, p: Boolean) {
      titulo = if (t.isEmpty()) "Chiptune Player" else t; artista = a; album = al; tocando = p
      val i = Intent(ctx, TocandoService::class.java).setAction("atualizar")
      if (Build.VERSION.SDK_INT >= 26) ctx.startForegroundService(i) else ctx.startService(i)
    }
  }

  private var trava: PowerManager.WakeLock? = null
  private var sessao: MediaSession? = null
  private val canal = "tocando"

  override fun onBind(intent: Intent?): IBinder? = null

  private fun pi(a: String, cod: Int): PendingIntent =
    PendingIntent.getService(this, cod, Intent(this, TocandoService::class.java).setAction(a), PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)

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
        })
        isActive = true
      }
    }
    val s = sessao!!
    s.setMetadata(MediaMetadata.Builder().putString(MediaMetadata.METADATA_KEY_TITLE, titulo)
      .putString(MediaMetadata.METADATA_KEY_ARTIST, artista).putString(MediaMetadata.METADATA_KEY_ALBUM, album).build())
    s.setPlaybackState(PlaybackState.Builder()
      .setActions(PlaybackState.ACTION_PLAY or PlaybackState.ACTION_PAUSE or PlaybackState.ACTION_PLAY_PAUSE or PlaybackState.ACTION_SKIP_TO_NEXT or PlaybackState.ACTION_SKIP_TO_PREVIOUS)
      .setState(if (tocando) PlaybackState.STATE_PLAYING else PlaybackState.STATE_PAUSED, PlaybackState.PLAYBACK_POSITION_UNKNOWN, 1f).build())
    val abrir = PendingIntent.getActivity(this, 0, Intent(this, MainActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_SINGLE_TOP),
      PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)
    @Suppress("DEPRECATION")
    val b = if (Build.VERSION.SDK_INT >= 26) Notification.Builder(this, canal) else Notification.Builder(this)
    fun acaoN(ico: Int, txt: String, a: String, cod: Int) = Notification.Action.Builder(Icon.createWithResource(this, ico), txt, pi(a, cod)).build()
    val n = b.setContentTitle(titulo).setContentText(if (artista.isEmpty()) album else artista)
      .setSmallIcon(applicationInfo.icon).setContentIntent(abrir).setOngoing(true).setShowWhen(false)
      .setVisibility(Notification.VISIBILITY_PUBLIC)
      .addAction(acaoN(android.R.drawable.ic_media_previous, "Anterior", "prev", 1))
      .addAction(acaoN(if (tocando) android.R.drawable.ic_media_pause else android.R.drawable.ic_media_play, if (tocando) "Pausar" else "Tocar", "toggle", 2))
      .addAction(acaoN(android.R.drawable.ic_media_next, "Próxima", "next", 3))
      .setStyle(Notification.MediaStyle().setMediaSession(s.sessionToken).setShowActionsInCompactView(0, 1, 2))
      .build()
    if (Build.VERSION.SDK_INT >= 29) startForeground(1, n, ServiceInfo.FOREGROUND_SERVICE_TYPE_MEDIA_PLAYBACK)
    else startForeground(1, n)
    if (trava == null) {
      trava = (getSystemService(POWER_SERVICE) as PowerManager).newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "chiptuneplayer:som")
      trava?.acquire()
    }
    return START_STICKY
  }

  override fun onDestroy() {
    sessao?.release(); sessao = null
    trava?.let { if (it.isHeld) it.release() }
    trava = null
    super.onDestroy()
  }
}
