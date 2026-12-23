import { useQuery } from "@tanstack/react-query";
import { fetchArtists, fetchLibrary, WHOLE } from "@web/api/library";
import { ChipSelect } from "@web/components/Form/ChipSelect";
import { openDialog } from "@web/components/Shell/openDialogs";
import { DEVICE_URL } from "@web/config";
import type { FC } from "react";
import { LuPlus } from "react-icons/lu";
import { useSearchParams } from "react-router-dom";

const NAMES = ["artist", "year", "format", "downloaded"] as const;
type FilterName = (typeof NAMES)[number];

/** The filters in the page's address, so that going back finds them again. */
export function useFilters() {
  const [params, setParams] = useSearchParams();
  const read = (name: FilterName) => params.get(name) ?? undefined;
  return {
    artistId: read("artist"),
    year: read("year"),
    format: read("format"),
    kept: read("downloaded") !== undefined || undefined,
    isOn: NAMES.some((name) => params.has(name)),
    set: (name: FilterName, value: string) =>
      setParams(
        (next) => {
          if (value) next.set(name, value);
          else next.delete(name);
          return next;
        },
        { replace: true }
      ),
  };
}

/** The filters of a list, and the way to add music where the header has no room for it. */
export const Filters: FC<{ of: "albums" | "songs" }> = ({ of }) => {
  const { artistId = "", year = "", format = "", kept, set } = useFilters();
  const library = useQuery({ queryKey: ["library", "summary"], queryFn: fetchLibrary });
  const artists = useQuery({
    queryKey: ["library", "artists", "names"],
    queryFn: () => fetchArtists(WHOLE),
  });
  const { years = [], formats = [] } = library.data ?? {};
  return (
    <>
      <ChipSelect
        label="Artist"
        options={[
          ["", artistId ? "All Artists" : "Artist"],
          ...(artists.data?.items.map(({ id, name }): [string, string] => [id, name]) ?? []),
        ]}
        value={artistId}
        on={artistId !== ""}
        onChange={(value) => set("artist", value)}
        className="*:max-w-48"
      />
      {of === "albums" ? (
        <ChipSelect
          label="Year"
          options={[
            ["", year ? "All Years" : "Year"],
            ...years.map((one): [string, string] => [String(one), String(one)]),
          ]}
          value={year}
          on={year !== ""}
          onChange={(value) => set("year", value)}
          className="max-xl:hidden"
        />
      ) : (
        <ChipSelect
          label="Format"
          options={[
            ["", format ? "All Formats" : "Format"],
            ...formats.map((one): [string, string] => [one, one.toUpperCase()]),
          ]}
          value={format}
          on={format !== ""}
          onChange={(value) => set("format", value)}
          className="max-lg:hidden"
        />
      )}
      {DEVICE_URL && (
        <button
          type="button"
          className="chip"
          aria-pressed={kept ?? false}
          onClick={() => set("downloaded", kept ? "" : "yes")}
        >
          Downloaded
        </button>
      )}
      <button
        type="button"
        className="icon-button -mr-2 ml-auto xl:hidden"
        aria-label="Add Music"
        title="Add Music"
        onClick={() => openDialog({ name: "add" })}
      >
        <LuPlus />
      </button>
    </>
  );
};
