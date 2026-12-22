# ADR-016: Play History

## Status

Accepted

## Context

What somebody plays, when, and how often shows moods, habits, and when they are awake. People want to see it themselves, on all their devices. Nothing on the server needs it: it recommends nothing and shows nobody what others play.

RSAuth has a key vault for data that a server keeps and cannot read, with one record format for every app ([RSAuth ADR-007](https://github.com/atb00ker/rsauth/blob/main/docs/adr/007-e2ee-vault.md), [ADR-023](https://github.com/atb00ker/rsauth/blob/main/docs/adr/023-shared-record-encryption.md)).

## Decision

**The server never gets a play that it can read.** While encryption is off, which is the default, the history stays on the device that played the music. With encryption on, the devices share it through the server, encrypted end to end.

- **What counts**: half of a track, or four minutes of a long one. Skipped parts are no listening. A play has a random id, the track with its title and artist, its start, and how long it was heard.
- **Counts are calculated on the device**: last played, most played, and "On This Day". The server has no totals.
- **Many plays to a chapter**: one record holds about 300 plays and always has the same size. A database dump shows neither how many plays an account has nor when they were added: a chapter has a random id and a random version, and no time.
- **Devices send every 15 minutes**, when the history opens, and before signing out, so that the time of an upload says little about one play.
- **The server checks three things** without reading: the chapter is sealed with the account's current key, it replaces the version that the device had read, and it stays within a size and a number of chapters. A device that was too late reads the chapter again and adds its plays then.
- **Ways to unlock**: a recovery key always, and the sign-in password, a passphrase, or security keys as the person likes. In a browser the key stays in memory, so a page that was loaded again asks for one of them. The desktop and Android apps keep it in the system's secret store until the person signs out, and ask at each start where the system has none. Locked devices send nothing, keep new plays, and play music as before.
- **Turning encryption off** moves the history to the device that does it, deletes it from the server, and ends the vault last. Other devices lose their copy.
- **A replaced key** encrypts every chapter again. Any unlocked device goes on when that was interrupted.
- **No cryptography is written here.** `packages/vault` builds RSAuth's module for the browser, and the page loads it only for accounts with encryption.

### What the Server Can Still Read

| Data | Why |
| --- | --- |
| Music files, tags, covers, and lyrics | Everybody on the server shares one library, and it is searched, edited, and streamed there |
| Playlists, with "Favourites" | Subsonic players, assistants, and shared links read them on the server |
| Which file it sends, at that moment | It has to send it. Homebeats neither stores nor logs it. Music kept on a device plays without a request |
| That an account has encryption, its ways to unlock, and roughly how large its history is (in steps of about 300 plays) | It keeps them |

Encrypting these on the server as well would not help: the key would be next to them. An encrypted disk covers a stolen one.

## Consequences

### Positive

- A stolen database or backup, and an administrator who looks into it, show no play.
- Nothing had to be converted: no version stored plays before.

### Negative

- Losing every way to unlock loses the history. Deleting it still works without the key.
- Plays on this device that wait to be sent, and the whole history while encryption is off, are readable for whoever uses the same browser profile. They stay there after signing out, because there may be no other copy.
- The secret store protects the key on a computer that is off or locked. On most desktops, other programs of the signed-in person can ask for it.
- Subsonic players cannot encrypt, so what they play is missing. Assistants cannot see the history.
- A server that was taken over could send a page that takes the key when a person unlocks. The native apps bring their own page.
- The server could hold back a chapter or answer with an older one. It cannot change one, or move it to another place, unnoticed.

## Alternatives Considered

| Alternative | Why rejected |
| --- | --- |
| Encryption on the server | The server does not need the data, and the key would be next to it |
| One record for each play | Shows how much somebody plays, and when |
| Plays from `scrobble`, stored readable | The history would then have a readable part |
| Encrypted playlists | Subsonic players, assistants, and shared links could not use them |
