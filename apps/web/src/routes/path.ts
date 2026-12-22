const path = {
  home: "/",
  signIn: "/sign-in",
  /** The link that sets the password of an invited account. Its secret is in the fragment. */
  enroll: "/enroll",
  /** What people without an account see. Its secret is in the fragment. */
  shared: "/shared",
  search: "/search",
  artists: "/artists",
  artist: (id: string) => `/artists/${id}`,
  albums: "/albums",
  album: (id: string) => `/albums/${id}`,
  songs: "/songs",
  folders: "/folders",
  folder: (folder: string) => (folder ? `/folders?in=${encodeURIComponent(folder)}` : "/folders"),
  playlists: "/playlists",
  playlist: (id: string) => `/playlists/${id}`,
  history: "/history",
  queue: "/queue",
  playing: "/playing",
  lyrics: (id: string) => `/songs/${id}/lyrics`,
  /** Many songs at once: those of an album, a playlist, and so on, or `songs` with their ids. */
  edit: (of: "album" | "artist" | "folder" | "playlist" | "songs", id: string) =>
    `/edit?${of}=${encodeURIComponent(id)}`,
  settings: (section: string) => `/settings/${section}`,
  notFound: "*",
};

export default path;
