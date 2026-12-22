import type { TrackResponse } from "@homebeats/contracts";
import { changeArtwork, editTracks, suggestTags } from "@web/api/library";
import Button from "@web/components/Button/Button";
import { Dialog } from "@web/components/Dialog/Dialog";
import { Field } from "@web/components/Form/Field";
import { notify } from "@web/components/Shell/Notices";
import { ArtworkPicker, useArtworkChange } from "@web/components/Tracks/ArtworkPicker";
import { Suggestions } from "@web/components/Tracks/Suggestions";
import { useMutate } from "@web/hooks/useMutate";
import { TAG_FIELDS, tagChanges, tagValues } from "@web/library/tags";
import path from "@web/routes/path";
import { type FC, useState } from "react";
import { Link } from "react-router-dom";

type EditTrackProps = { track: TrackResponse; onClose: () => void };

/** The tags and the cover of one song. */
export const EditTrack: FC<EditTrackProps> = ({ track, onClose }) => {
  const [before] = useState(() => tagValues(track));
  const [values, setValues] = useState(before);
  const artwork = useArtworkChange((image) => changeArtwork("tracks", track.id, image));

  const save = useMutate(async () => {
    const changes = tagChanges(before, values);
    if (Object.keys(changes).length === 0) return;
    const [failed] = (await editTracks([track.id], changes)).failed;
    if (failed) throw new Error(failed.message);
  }, ["library", "playlists"]);

  return (
    <Dialog title="Edit Tags" onClose={onClose} wide>
      <form
        className="flex flex-col gap-4"
        onSubmit={(event) => {
          event.preventDefault();
          save.mutate(undefined, {
            onSuccess: () => {
              notify("Saved");
              onClose();
            },
          });
        }}
      >
        <div className="flex flex-col gap-5 sm:flex-row">
          <ArtworkPicker of="tracks" id={track.id} change={artwork} />
          <div className="grid flex-1 grid-cols-2 content-start gap-3">
            {TAG_FIELDS.map(({ name, label, numeric }) => (
              <Field
                key={name}
                label={label}
                type={numeric ? "number" : "text"}
                min={numeric ? 1 : undefined}
                value={values[name]}
                onChange={(event) => setValues({ ...values, [name]: event.currentTarget.value })}
              />
            ))}
          </div>
        </div>
        <Suggestions
          action="Look Up on MusicBrainz"
          load={() => suggestTags(track.id)}
          describe={(found) => ({
            title: found.title ?? track.title,
            detail: [found.artist, found.album, found.year].filter(Boolean).join(" · "),
          })}
          onPick={(found) => {
            const suggested = tagValues(found);
            // Keeps what the suggestion does not know.
            const known = Object.entries(suggested).filter(([, value]) => value !== "");
            setValues({ ...values, ...Object.fromEntries(known) });
          }}
        />
        <div className="flex flex-wrap items-center justify-end gap-2">
          <p className="mr-auto text-xs text-muted">
            Written into the file on the server.{" "}
            <Link to={path.lyrics(track.id)} className="text-link" onClick={onClose}>
              Edit Lyrics
            </Link>
          </p>
          <Button onClick={onClose}>Cancel</Button>
          <Button type="submit" variant="primary" disabled={save.isPending}>
            Save
          </Button>
        </div>
      </form>
    </Dialog>
  );
};
