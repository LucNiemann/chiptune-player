// Chiptune Player (programa para Android) — serviço em primeiro plano: o Android não fecha o programa
// nem corta o som quando a tela apaga. Mostra o aviso "Chiptune Player" na barra de notificações.
// Copyright (C) 2026 Luc Niemann — https://github.com/LucNiemann/chiptune-player
// SPDX-License-Identifier: GPL-3.0-or-later
package io.github.lucniemann.chiptuneplayer

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Intent
import android.content.pm.ServiceInfo
import android.os.Build
import android.os.IBinder
import android.os.PowerManager

class TocandoService : Service() {
  private var trava: PowerManager.WakeLock? = null

  override fun onBind(intent: Intent?): IBinder? = null

  override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
    val canal = "tocando"
    val nm = getSystemService(NOTIFICATION_SERVICE) as NotificationManager
    if (Build.VERSION.SDK_INT >= 26) {
      nm.createNotificationChannel(NotificationChannel(canal, "Tocando", NotificationManager.IMPORTANCE_LOW))
    }
    val abrir = PendingIntent.getActivity(this, 0, Intent(this, MainActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_SINGLE_TOP),
      PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)
    val b = if (Build.VERSION.SDK_INT >= 26) Notification.Builder(this, canal) else @Suppress("DEPRECATION") Notification.Builder(this)
    val n = b.setContentTitle("Chiptune Player").setContentText("Tocando")
      .setSmallIcon(applicationInfo.icon).setContentIntent(abrir).setOngoing(true).build()
    if (Build.VERSION.SDK_INT >= 29) startForeground(1, n, ServiceInfo.FOREGROUND_SERVICE_TYPE_MEDIA_PLAYBACK)
    else startForeground(1, n)
    if (trava == null) {
      trava = (getSystemService(POWER_SERVICE) as PowerManager).newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "chiptuneplayer:som")
      trava?.acquire()
    }
    return START_STICKY
  }

  override fun onDestroy() {
    trava?.let { if (it.isHeld) it.release() }
    trava = null
    super.onDestroy()
  }
}
