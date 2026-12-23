// Music files from a file chooser or from something that was dropped.

const ENDINGS = "mp3 flac ogg oga opus m4a m4b aac wav aif aiff wv ape mpc".split(" ");

/** For the `accept` of a file chooser. */
export const MUSIC = [...ENDINGS.map((ending) => `.${ending}`), "audio/*"].join(",");

/** Leaves out covers, notes, and what else lies in a folder of music. */
export function onlyMusic(files: File[]): File[] {
  return files.filter(({ name }) => ENDINGS.includes(name.split(".").pop()?.toLowerCase() ?? ""));
}

async function read(entry: FileSystemEntry): Promise<File[]> {
  if (entry.isFile) {
    const file = entry as FileSystemFileEntry;
    return [await new Promise<File>((resolve, reject) => file.file(resolve, reject))];
  }
  const reader = (entry as FileSystemDirectoryEntry).createReader();
  const files: File[] = [];
  // It answers a part at a time, and nothing at the end.
  for (;;) {
    const part = await new Promise<FileSystemEntry[]>((resolve, reject) =>
      reader.readEntries(resolve, reject)
    );
    if (part.length === 0) return onlyMusic(files);
    for (const inner of part) files.push(...(await read(inner)));
  }
}

/** The files that were dropped, with the music in dropped folders. */
export async function filesOf(dropped: DataTransfer): Promise<File[]> {
  // The browser takes the list back after the first pause.
  const entries = [...dropped.items].flatMap((item) => item.webkitGetAsEntry() ?? []);
  return (await Promise.all(entries.map(read))).flat();
}
