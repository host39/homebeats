# Requirements Coverage

Where each requirement in [requirements.md](./requirements.md) is tracked. "Server" issues are the API and MCP server; "client" issues are the apps.

| Requirement | Server | Client |
| --- | --- | --- |
| Accounts with RSAuth, server music directory, upload, streaming | [#5](https://github.com/host39/homebeats/issues/5) | [#10](https://github.com/host39/homebeats/issues/10), [#12](https://github.com/host39/homebeats/issues/12), [#13](https://github.com/host39/homebeats/issues/13), [#14](https://github.com/host39/homebeats/issues/14) |
| Browse by artist, album, folder and recently added; search | [#5](https://github.com/host39/homebeats/issues/5) | [#10](https://github.com/host39/homebeats/issues/10) |
| Shuffle, repeat, volume | Not applicable, playback state lives in the player | [#10](https://github.com/host39/homebeats/issues/10) |
| Equalizer, if its value justifies the effort | Not applicable | [#10](https://github.com/host39/homebeats/issues/10): five bands and a volume boost in the web app |
| Playlists that sync across devices, relative-path M3U | [#7](https://github.com/host39/homebeats/issues/7) | [#10](https://github.com/host39/homebeats/issues/10) |
| Synchronized lyrics in LRC | [#7](https://github.com/host39/homebeats/issues/7), [#8](https://github.com/host39/homebeats/issues/8) | [#10](https://github.com/host39/homebeats/issues/10) |
| Artwork, tag editing, batch edits, lyrics and metadata lookup | [#8](https://github.com/host39/homebeats/issues/8) | [#15](https://github.com/host39/homebeats/issues/15) |
| Play history, encrypted end to end ([ADR-016](../adr/016-play-history.md)) | [#40](https://github.com/host39/homebeats/issues/40) | [#40](https://github.com/host39/homebeats/issues/40) |
| Compatible third-party players (Subsonic) | [#6](https://github.com/host39/homebeats/issues/6) | Not applicable |
| Offline downloads on by default, whole library, selection or streaming only, original formats | [#11](https://github.com/host39/homebeats/issues/11) | [#11](https://github.com/host39/homebeats/issues/11) |
| Assistant access and AI playlists | [#9](https://github.com/host39/homebeats/issues/9) | Not applicable |
| Import from other sites | [#16](https://github.com/host39/homebeats/issues/16) | [#16](https://github.com/host39/homebeats/issues/16) |
| Send audio to another person | [#17](https://github.com/host39/homebeats/issues/17) | [#17](https://github.com/host39/homebeats/issues/17) |
| A music catalog, subscriptions or licensing | Out of scope | Out of scope |

The first complete experience is one flow across these issues: upload a track, fix its tags and lyrics, put it in a playlist on one device, then play it offline or in a compatible player on another.
