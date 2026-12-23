import { SearchResults } from "@web/components/Library/SearchResults";
import { useSearch } from "@web/hooks/useSearch";
import path from "@web/routes/path";
import { type FC, useRef, useState } from "react";
import { LuSearch, LuX } from "react-icons/lu";
import { useNavigate } from "react-router-dom";

/** How many of each kind show below the box. The search page has more. */
const SHOWN = 4;

/** The search in the top bar, with the best results right below it. */
export const SearchBox: FC = () => {
  const navigate = useNavigate();
  const form = useRef<HTMLFormElement>(null);
  const [text, setText] = useState("");
  const [open, setOpen] = useState(false);
  const { query, results, nothing } = useSearch(text);

  const leave = () => {
    setOpen(false);
    form.current?.querySelector("input")?.blur();
  };

  return (
    <search>
      <form
        ref={form}
        className="relative w-75"
        onSubmit={(event) => {
          event.preventDefault();
          leave();
          navigate(`${path.search}?q=${encodeURIComponent(text.trim())}`);
        }}
        onFocus={() => setOpen(true)}
        onBlur={(event) => {
          if (!event.currentTarget.contains(event.relatedTarget)) setOpen(false);
        }}
        onKeyDown={(event) => {
          if (event.key === "Escape") leave();
        }}
      >
        <label className="flex h-9.5 items-center gap-2.5 rounded-full bg-canvas px-4 text-muted focus-within:bg-surface focus-within:outline-2 focus-within:outline-fg">
          <LuSearch className="shrink-0 text-base" aria-hidden />
          <input
            data-search
            type="search"
            aria-label="Search"
            placeholder="Search"
            autoComplete="off"
            className="min-w-0 flex-1 bg-transparent pr-5 text-fg placeholder:text-muted focus:outline-none"
            value={text}
            onChange={(event) => setText(event.currentTarget.value)}
          />
          {text === "" && <kbd className="key-cap bg-surface">Ctrl K</kbd>}
        </label>
        {text !== "" && (
          <button
            type="button"
            className="icon-button absolute top-0 right-1 size-9.5 text-base"
            aria-label="Clear"
            onClick={() => {
              setText("");
              form.current?.querySelector("input")?.focus();
            }}
          >
            <LuX />
          </button>
        )}
        {open && query !== "" && text.trim() !== "" && (
          <div className="popover-panel absolute top-full right-0 z-10 mt-1.5 max-h-[calc(100dvh-5rem)] w-128 overflow-y-auto p-3">
            {nothing && <p className="p-3 text-muted">Nothing matches “{query}”.</p>}
            {results && (
              <SearchResults
                results={results}
                most={SHOWN}
                onPick={() => {
                  leave();
                  setText("");
                }}
              />
            )}
            {!nothing && (
              <button type="submit" className="list-row w-full text-accent-text">
                All Results
              </button>
            )}
          </div>
        )}
      </form>
    </search>
  );
};
