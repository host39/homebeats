# ADR-011: MCP Server

## Status

Accepted

## Context

People want to ask an assistant for a playlist, for example quiet music for a rainy evening, and hear it from their own library. The Model Context Protocol (MCP) lets any assistant that speaks it use tools of a server.

## Decision

The API serves MCP at `/mcp` with the official Rust SDK (`rmcp`). [Assistants](../mcp.md) explains how to connect and lists the tools.

- **One more adapter**: like `/rest` ([ADR-009](./009-subsonic-players.md)), the tools call the services behind `/api/v1`, with the same rights. A playlist an assistant makes is an ordinary playlist that every client shows.
- **The assistant chooses**: Homebeats has no model and sends the library nowhere by itself. The tools offer titles, artists, genres, and years, and the assistant that the person connected makes the choice.
- **Sign-in with an access token**: a personal access token in the `Authorization` header. One that may only read opens the reading tools.
- **No sessions**: every request stands alone, as protocol version 2026-07-28 asks. Clients of earlier versions work too.
- **Short answers**: a track is a line of facts, without paths or file details, because assistants pay for every word. A page has at most 200 tracks.
- **Lookups suggest**: tags and lyrics from public databases are shown to the assistant and saved by a second call, as in the apps ([ADR-008](./008-tags-artwork-and-lookups.md)).

## Consequences

### Positive

- Nothing more to install or run.
- Playlists, lyrics, and tags can be managed in words.

### Negative

- Track names go to the assistant's provider once a person connects it.
- Assistants that only sign in with OAuth, such as some hosted chat apps, cannot connect.
- Text in tags is written by whoever made the file. An assistant could mistake it for an instruction, so give it a token that may only read unless it should make changes.

## Alternatives Considered

| Alternative | Why rejected |
| --- | --- |
| A separate MCP program | One more thing to install, with a copy of the rules or a second client of the API |
| A playlist generator inside Homebeats | Needs a model, its key, and its costs on every server |

## References

- [Model Context Protocol](https://modelcontextprotocol.io/)
