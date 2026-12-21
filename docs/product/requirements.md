# Homebeats Requirements

The product is described in [the idea](./idea.md). [Coverage](./coverage.md) maps every requirement to an issue.

## The product

Homebeats is a self-hosted music service for people's own libraries. It should feel as convenient as a streaming service while keeping the user's files and allowing use from familiar third-party players. It is not a catalog or a subscription service. The product should be fast and pleasant on web, desktop and phone.

## Library and playback

- Add music from a supported device, have it appear across the library, and browse by artist, album, folder or recently added. Search should find a known song without requiring the user to remember its folder. Play it anywhere with the expected controls: shuffle, repeat, volume and playlist actions. Add an equalizer if its value justifies the effort.
- Create a playlist once and see changes across devices. Let the user take it elsewhere in a portable playlist format that does not depend on local absolute paths. Support playback through compatible players as well as first-party apps.
- View artwork, correct tags, and add, retrieve or edit synchronized lyrics. Edits should be practical from a phone, with bulk edits available where larger screens make them useful. Retain interoperable formats for lyrics and playlists. Allow an assistant to find tracks by meaningful metadata and assemble playlists from the user's library, for example music for a particular mood.

### Additional project details

- The chosen product name is Homebeats. Provide web, Windows, macOS, Linux, Android and iOS access to a self-hosted library with users, a server music directory, upload from clients, library and playlist sync, and streaming. Use RS Auth. Verify Subsonic compatibility against ecosystems such as Navidrome/Airsonic and DSub/Ultrasonic.
- Browse by album, artist, folder and recently added; search music; include volume, shuffle, repeat and add/remove from playlists. Add equalizer if straightforward. Fetch artwork and investigate MusicBrainz or alternatives for metadata. Edit metadata and lyrics on phones, support batch updates on larger screens, and allow both manual lyrics and third-party retrieval. Use LRC and portable relative-path M3U playlists.
- Make MCP first-class: expose track names, genres and other metadata for AI playlists by mood/prompt, lyrics work and library management. Keep playlists synchronized wherever created.

## Offline behavior

- Keep offline downloads enabled by default. Let the listener choose the whole library, selected music, or streaming only. When downloads are enabled, keep local copies current automatically. Play downloaded tracks without internet access without making the listener think about a separate cache.
- Keep files accessible to the person who owns them, retain original server formats, and let the user change the storage location. Use sensible folder organization and defaults so configuration is not required for a normal install.

### Additional project details

- Default offline downloads on. Let users select the entire library or a subset, or turn downloads off for streaming only. Keep copies automatically up to date in the original server format, not forced MP3. Use OS-appropriate default storage, keep files visible, allow a different directory and standard album organization, and play without connectivity.

## Additional scope and validation

### Additional project details

- Track input from yt-dlp (the successor to youtube-dl) or a better multi-site downloader separately from optional sending/sharing of audio. Do not turn the product into a music supplier or licensing system; keep GitHub feature requests focused on behavior.

Evaluate a supported multi-site source importer and sending audio to another person as separate feature decisions. A first complete experience should let someone upload a track, fix its tags and lyrics, put it in a playlist from one device, and play it offline or in a compatible player on another. Do not treat a particular artwork provider, downloader or visual layout as a requirement.
