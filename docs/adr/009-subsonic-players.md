# ADR-009: Subsonic Players

## Status

Accepted

## Context

Many music players speak the Subsonic protocol, which Navidrome, Airsonic, and others serve. Speaking it lets people use their Homebeats library in those players today. The protocol signs in with a password, or with an MD5 hash of the password and a salt. rsauth never sees account passwords ([ADR-005](./005-authentication-with-rsauth.md)), so it cannot check either.

## Decision

The API serves the protocol at `/rest`, version 1.16.1 with the [OpenSubsonic](https://opensubsonic.netlify.app/) additions, in XML and JSON. It is one more adapter over the services behind `/api/v1`, with the same rules about who may do what. [Subsonic Players](../subsonic.md) lists the calls and explains how to connect.

### Sign-In

- **Player password**: `POST /player-password` makes a random password with 120 bits, shows it once, and replaces the earlier one. The account's own password never works in a player. Only a signed-in person can make one: an access token ends, and what it makes must not outlast it. The server has to read the password to check the MD5 hash, so it is stored sealed with a key derived from `SECRET_KEY`, not hashed.
- **API key**: OpenSubsonic players can send a personal access token instead. A token that may only read cannot change playlists or start a scan.
- Every call checks that the account is still active, so disabling it stops its players at once.
- Changing or recovering the account's password ends the player password, and so does an administrator's change of the account. It is the same rule as for access tokens: what somebody made while they knew the old password must not outlast it. The person makes a new one under Settings, Devices and Subsonic.

### Library

- Folders in the protocol are artists that hold albums, not the folders on disk. Players that browse by folder and by tag then show the same library.
- Playlists are the ones the apps use, so a change in a player appears everywhere.
- Lists Homebeats does not keep, such as favorites and podcasts, are empty, so players do not show an error. Actions on them, such as adding a star, fail with a message, so nobody believes a favorite was saved.
- Reports of played songs are accepted and dropped.

## Consequences

### Positive

- Existing players work, without weakening the account's own sign-in.
- A lost phone is cut off with one call.

### Negative

- All players of an account share one password. An API key for each player avoids that where the player supports it.
- Someone with both the database and `SECRET_KEY` can read player passwords. They open only that account's music.
- A new `SECRET_KEY` ends all player passwords.
- Every player has to be set up again after the account's password changes.
- Players put their credentials in URLs, so a reverse proxy must not log the query of `/rest`.

## Alternatives Considered

| Alternative | Why rejected |
| --- | --- |
| Only API keys | Few players support them so far |
| The account's password in players | The server would have to keep it readable, which gives up what rsauth protects |
| Transcoding for slow connections | Needs an encoder in the image. Players show the original file's format and can play the common ones |

## References

- [Subsonic API](https://www.subsonic.org/pages/api.jsp)
- [ADR-006: Music Library](./006-music-library.md)
