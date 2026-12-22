# Assistants

An assistant that speaks MCP can search your library, make and change playlists, and fix lyrics and tags. [ADR-011](./adr/011-mcp-server.md) has the reasons behind it.

## Connect an Assistant

1. Make an access token in the web app under Settings, Assistants (or with `POST /api/auth/tokens` soon after signing in). A token can only look unless you allow changes, which playlists and edits need.
2. Add an MCP server of the type Streamable HTTP with the address `https://music.example.com/mcp` and the header `Authorization: Bearer <token>`.

For example in Claude Code:

```bash
claude mcp add --transport http homebeats https://music.example.com/mcp --header "Authorization: Bearer <token>"
```

Then ask, for example: "Make a playlist for a rainy evening, about an hour, nothing loud."

The assistant's provider sees the names of the tracks it looks up. An assistant cannot see your [play history](./adr/016-play-history.md), which the server cannot read either.

## Tools

| Tool | Does |
| --- | --- |
| `library_overview` | Totals and genres |
| `find_tracks`, `find_albums` | Search by words, genre, and years, in order or at random |
| `list_playlists`, `get_playlist` | Your playlists |
| `create_playlist`, `change_playlist`, `delete_playlist` | Changes them on all your devices |
| `get_lyrics`, `suggest_lyrics`, `save_lyrics` | Reads, looks up, and saves lyrics |
| `suggest_tags`, `edit_tags` | Looks up tags, and writes them into the files you may edit |
