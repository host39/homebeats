/** `3:07`, or `1:02:03`. */
export function clock(seconds: number): string {
  const whole = Math.max(0, Math.floor(seconds));
  const rest = String(whole % 60).padStart(2, "0");
  const minutes = Math.floor(whole / 60);
  if (minutes < 60) return `${minutes}:${rest}`;
  return `${Math.floor(minutes / 60)}:${String(minutes % 60).padStart(2, "0")}:${rest}`;
}

/** `42 Min`, or `3 h 5 Min`. */
export function length(milliseconds: number): string {
  const minutes = Math.round(milliseconds / 60_000);
  if (minutes < 60) return `${minutes} Min`;
  const hours = Math.floor(minutes / 60);
  return minutes % 60 === 0 ? `${hours} h` : `${hours} h ${minutes % 60} Min`;
}

export function plural(count: number, one: string, many = `${one}s`): string {
  return `${count.toLocaleString()} ${count === 1 ? one : many}`;
}

export function fileSize(bytes: number): string {
  const [value, unit] = bytes < 1e9 ? [bytes / 1e6, "MB"] : [bytes / 1e9, "GB"];
  return `${value.toLocaleString(undefined, { maximumFractionDigits: 1 })} ${unit}`;
}

export function day(time: string): string {
  return new Date(time).toLocaleDateString(undefined, { dateStyle: "medium" });
}

const UNITS = [
  ["Year", 365 * 86_400],
  ["Month", 30 * 86_400],
  ["Week", 7 * 86_400],
  ["Day", 86_400],
  ["Hour", 3600],
  ["Minute", 60],
] as const;

/** `3 Days Ago` */
export function ago(time: string): string {
  const seconds = (Date.now() - new Date(time).getTime()) / 1000;
  for (const [unit, size] of UNITS) {
    if (seconds >= size) return `${plural(Math.floor(seconds / size), unit)} Ago`;
  }
  return "Just Now";
}

/** `FLAC`, from the end of the file's name. */
export function fileFormat({ path }: { path: string }): string {
  return /\.([^./]+)$/.exec(path)?.[1]?.toUpperCase() ?? "";
}

export function fileName({ path }: { path: string }): string {
  return path.slice(path.lastIndexOf("/") + 1);
}
