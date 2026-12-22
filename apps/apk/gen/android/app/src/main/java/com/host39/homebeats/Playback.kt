package com.host39.homebeats

import org.json.JSONObject

/** What the page plays. Times are in milliseconds. */
data class Playback(
  val title: String,
  val artist: String,
  val album: String,
  val artwork: String,
  val playing: Boolean,
  val position: Long,
  val duration: Long
) {
  companion object {
    fun read(text: String): Playback = JSONObject(text).run {
      Playback(
        getString("title"),
        getString("artist"),
        getString("album"),
        getString("artwork"),
        getBoolean("playing"),
        getLong("position"),
        getLong("duration")
      )
    }
  }
}
