import { useMutation } from "@tanstack/react-query";
import { describe as describeError } from "@web/api/client";
import Button from "@web/components/Button/Button";
import { Problem } from "@web/components/Form/Problem";
import { type ReactNode, useState } from "react";
import { LuSparkles } from "react-icons/lu";

type SuggestionsProps<T> = {
  /** The button that asks, for example "Suggest Tags". */
  action: string;
  load: () => Promise<T[]>;
  describe: (found: T) => { title: string; detail: string; image?: ReactNode };
  onPick: (found: T) => void;
};

/** Asks the public databases, and offers what they know. Picking one changes nothing yet. */
export function Suggestions<T>({ action, load, describe, onPick }: SuggestionsProps<T>) {
  const [hidden, setHidden] = useState(false);
  const found = useMutation({ mutationFn: load, meta: { quiet: true } });
  return (
    <div>
      <Button
        disabled={found.isPending}
        onClick={() => {
          setHidden(false);
          found.mutate();
        }}
      >
        <LuSparkles aria-hidden />
        {action}
      </Button>
      <Problem text={found.error && describeError(found.error)} />
      {found.data?.length === 0 && <p className="mt-3 text-sm text-muted">Nothing was found.</p>}
      {!hidden && found.data && found.data.length > 0 && (
        <ul className="mt-2 max-h-60 overflow-y-auto rounded-lg border border-line p-1">
          {found.data.map((item, index) => {
            const { title, detail, image } = describe(item);
            return (
              // The list never changes order.
              // biome-ignore lint/suspicious/noArrayIndexKey: suggestions have no ids
              <li key={index}>
                <button
                  type="button"
                  className="list-row w-full text-left"
                  onClick={() => {
                    setHidden(true);
                    onPick(item);
                  }}
                >
                  {image}
                  <span className="min-w-0">
                    <span className="block truncate text-sm font-medium">{title}</span>
                    <span className="block truncate text-xs text-muted">{detail}</span>
                  </span>
                </button>
              </li>
            );
          })}
        </ul>
      )}
    </div>
  );
}
