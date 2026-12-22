package com.host39.homebeats

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.content.pm.ServiceInfo
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.drawable.Icon
import android.media.AudioManager
import android.media.MediaMetadata
import android.media.session.MediaSession
import android.media.session.PlaybackState
import android.os.Build
import android.os.Handler
import android.os.IBinder
import android.os.Looper
import android.os.PowerManager
import java.io.IOException
import java.net.URL
import java.util.concurrent.Executors

/**
 * Keeps the app running while the page plays in the background, and gives the lock screen,
 * headsets, and the notification their controls. A web view has no media session of its own.
 */
class PlaybackService : Service() {
  private val main = Handler(Looper.getMainLooper())
  private val covers = Executors.newSingleThreadExecutor()
  private val stop = Runnable { stopSelf() }
  private lateinit var session: MediaSession
  private lateinit var wakeLock: PowerManager.WakeLock
  private var cover: Bitmap? = null
  private var coverAddress = ""

  /** Headphones were pulled out. */
  private val unplugged = object : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) = send(PAUSE)
  }

  override fun onBind(intent: Intent?): IBinder? = null

  override fun onCreate() {
    super.onCreate()
    val channel = NotificationChannel(CHANNEL, getString(R.string.playback), NotificationManager.IMPORTANCE_LOW)
    getSystemService(NotificationManager::class.java).createNotificationChannel(channel)
    wakeLock = getSystemService(PowerManager::class.java)
      .newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "homebeats:playback")
    wakeLock.setReferenceCounted(false)
    session = MediaSession(this, "homebeats")
    session.setCallback(object : MediaSession.Callback() {
      override fun onPlay() = send(PLAY)
      override fun onPause() = send(PAUSE)
      override fun onStop() = send(PAUSE)
      override fun onSkipToNext() = send(NEXT)
      override fun onSkipToPrevious() = send(PREVIOUS)
      override fun onSeekTo(position: Long) = send(SEEK, position)
    })
    session.isActive = true
    registerReceiver(unplugged, IntentFilter(AudioManager.ACTION_AUDIO_BECOMING_NOISY))
    running = this
  }

  override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
    // From the buttons of the notification, on Android 12 and older.
    intent?.action?.let { send(it) }
    refresh()
    return START_NOT_STICKY
  }

  override fun onTaskRemoved(rootIntent: Intent?) {
    send(PAUSE)
    stopSelf()
  }

  override fun onDestroy() {
    running = null
    main.removeCallbacks(stop)
    unregisterReceiver(unplugged)
    covers.shutdown()
    wakeLock.release()
    session.release()
    super.onDestroy()
  }

  private fun send(command: String, position: Long = 0) {
    onCommand?.invoke(command, position)
  }

  private fun refresh() {
    val now = playback ?: return stopSelf()
    main.removeCallbacks(stop)
    if (now.playing) {
      wakeLock.acquire(now.duration + SPARE_MS)
    } else {
      wakeLock.release()
      main.postDelayed(stop, PAUSED_MS)
    }
    if (now.artwork != coverAddress) loadCover(now.artwork)
    session.setMetadata(
      MediaMetadata.Builder()
        .putString(MediaMetadata.METADATA_KEY_TITLE, now.title)
        .putString(MediaMetadata.METADATA_KEY_ARTIST, now.artist)
        .putString(MediaMetadata.METADATA_KEY_ALBUM, now.album)
        .putLong(MediaMetadata.METADATA_KEY_DURATION, now.duration)
        .putBitmap(MediaMetadata.METADATA_KEY_ALBUM_ART, cover)
        .build()
    )
    val state = if (now.playing) PlaybackState.STATE_PLAYING else PlaybackState.STATE_PAUSED
    session.setPlaybackState(
      PlaybackState.Builder()
        .setState(state, now.position, if (now.playing) 1f else 0f)
        .setActions(ACTIONS)
        .build()
    )
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
      startForeground(NOTIFICATION, notification(now), ServiceInfo.FOREGROUND_SERVICE_TYPE_MEDIA_PLAYBACK)
    } else {
      startForeground(NOTIFICATION, notification(now))
    }
  }

  private fun notification(now: Playback): Notification {
    val open = Intent(this, MainActivity::class.java)
    val style = Notification.MediaStyle()
      .setMediaSession(session.sessionToken)
      .setShowActionsInCompactView(0, 1, 2)
    val toggle = if (now.playing) {
      button(PAUSE, R.string.pause, android.R.drawable.ic_media_pause)
    } else {
      button(PLAY, R.string.play, android.R.drawable.ic_media_play)
    }
    return Notification.Builder(this, CHANNEL)
      .setSmallIcon(R.drawable.ic_playing)
      .setContentTitle(now.title)
      .setContentText(now.artist)
      .setLargeIcon(cover)
      .setContentIntent(PendingIntent.getActivity(this, 0, open, PendingIntent.FLAG_IMMUTABLE))
      .setVisibility(Notification.VISIBILITY_PUBLIC)
      .setOngoing(now.playing)
      .setStyle(style)
      .addAction(button(PREVIOUS, R.string.previous, android.R.drawable.ic_media_previous))
      .addAction(toggle)
      .addAction(button(NEXT, R.string.next, android.R.drawable.ic_media_next))
      .build()
  }

  private fun button(command: String, label: Int, icon: Int): Notification.Action {
    val intent = Intent(this, PlaybackService::class.java).setAction(command)
    val pending = PendingIntent.getService(this, 0, intent, PendingIntent.FLAG_IMMUTABLE)
    return Notification.Action.Builder(Icon.createWithResource(this, icon), getString(label), pending).build()
  }

  private fun loadCover(address: String) {
    coverAddress = address
    cover = null
    covers.execute {
      val loaded = try {
        URL(address).openStream().use(BitmapFactory::decodeStream)
      } catch (_: IOException) {
        // The song has no cover.
        null
      }
      main.post {
        if (loaded != null && running === this && coverAddress == address) {
          cover = loaded
          refresh()
        }
      }
    }
  }

  companion object {
    private const val CHANNEL = "playback"
    private const val NOTIFICATION = 1
    private const val PLAY = "play"
    private const val PAUSE = "pause"
    private const val NEXT = "next"
    private const val PREVIOUS = "previous"
    private const val SEEK = "seek"
    private const val ACTIONS = PlaybackState.ACTION_PLAY or
      PlaybackState.ACTION_PAUSE or
      PlaybackState.ACTION_PLAY_PAUSE or
      PlaybackState.ACTION_SKIP_TO_NEXT or
      PlaybackState.ACTION_SKIP_TO_PREVIOUS or
      PlaybackState.ACTION_SEEK_TO

    /** How long the controls stay after a pause. */
    private const val PAUSED_MS = 10 * 60 * 1000L

    /** Time to load the next song before the phone may sleep. */
    private const val SPARE_MS = 60 * 1000L

    private var running: PlaybackService? = null
    private var playback: Playback? = null

    /** Tells the page what someone pressed. */
    var onCommand: ((command: String, position: Long) -> Unit)? = null

    fun show(context: Context, now: Playback) {
      playback = now
      val service = running
      if (service != null) {
        service.refresh()
      } else if (now.playing) {
        context.startForegroundService(Intent(context, PlaybackService::class.java))
      }
    }
  }
}
