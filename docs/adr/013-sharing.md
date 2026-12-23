# ADR-013: Sharing With Links

## Status

Accepted

## Context

People want to send a song or a playlist to someone who has no account on their server. That is a different act from importing ([ADR-012](./012-imports.md)): the person decides what leaves, who gets it, and for how long.

## Decision

A person makes a link to one track, one album, or one of their own playlists, and sends it any way they like. Homebeats sends no messages itself.

- **The receiver needs no account**: the link opens a page that plays the music, and nothing else of the library.
- **Downloads are a choice**: the person allows them per link, off to begin with. With them the page also saves the files in their original format. Without them the download route refuses, but a browser has to receive music to play it, so this keeps honest people from saving files and nobody else.
- **It ends**: after the days the person picks, 1 to 30. The person sees their links, and ends any of them at once. A link also stops when its owner's account is disabled, or when what it opens is deleted.
- **It follows the music**: a shared playlist or album shows its current tracks. A track added to it later can be opened too.
- **The link is the key**: it holds the share's id and a signature made with `SECRET_KEY`, so it cannot be guessed, and the database holds nothing that opens it. The owner can copy it again.
- **It stays out of logs**: the page is `/shared#<token>`, and browsers keep that part to themselves. The API takes the token in the query, which Homebeats does not log.

The routes are `/api/v1/shares` for the owner, and `/api/v1/shared` for whoever has a link.

## Consequences

### Positive

- Nothing to set up, and nothing to install for the receiver.
- The person stays in control after sending.

### Negative

- Whoever gets the link from the receiver can use it too, and what they save stays with them.
- A new `SECRET_KEY` breaks every link.
- A link stays open when its owner's password changes or is recovered, since the receivers have nothing to do with that. It opens only what was shared, and the owner can end it.
- An album is known by its artist and title. Changing these ends its links.
- People are responsible for having the right to share what they send.

## Alternatives Considered

| Alternative | Why rejected |
| --- | --- |
| Sending files by mail or messenger from the server | Needs accounts at other services, and gives up control after sending |
| Accounts for receivers | Too much for one song |
| Links without an end | People forget them, and they stay open |
