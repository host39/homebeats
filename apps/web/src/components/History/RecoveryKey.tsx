import { saveFile } from "@web/api/files";
import Button from "@web/components/Button/Button";
import { CopyLink } from "@web/components/Form/CopyLink";
import { Problem } from "@web/components/Form/Problem";
import { DefaultLoading } from "@web/components/Suspense/DefaultLoading";
import { loadCrypto } from "@web/history/vault";
import { useAsync } from "@web/hooks/useAsync";
import { useServer } from "@web/hooks/useDevice";
import { type FC, useEffect, useState } from "react";
import { LuDownload } from "react-icons/lu";

type RecoveryKeyProps = {
  /** The button that goes on, for example "Continue". */
  action: string;
  onSaved: (recovery: string) => Promise<void>;
};

/** Shows a new recovery key. It is only used once the person says that it is saved. */
export const RecoveryKey: FC<RecoveryKeyProps> = ({ action, onSaved }) => {
  const server = useServer();
  const { busy, problem, run } = useAsync();
  const [recovery, setRecovery] = useState<string>();
  const [saved, setSaved] = useState(false);
  const [failed, setFailed] = useState(false);
  useEffect(() => {
    loadCrypto().then(
      (crypto) => setRecovery((made) => made ?? crypto.newRecoveryKey()),
      () => setFailed(true)
    );
  }, []);
  if (failed) return <Problem text="The encryption could not load. Close this and try again." />;
  if (recovery === undefined) return <DefaultLoading />;
  const text = `Homebeats recovery key for ${server}\n\n${recovery}\n`;
  return (
    <div className="flex flex-col gap-3">
      <p className="text-muted">
        This key opens your history when nothing else does. It is shown only once. Keep it in a
        password manager or on paper.
      </p>
      <CopyLink label="Recovery Key" link={recovery} />
      <Button
        className="self-start"
        onClick={() =>
          void run(() => saveFile(new Blob([text], { type: "text/plain" }), "homebeats-key.txt"))
        }
      >
        <LuDownload aria-hidden />
        Save as a File
      </Button>
      <label className="flex items-center gap-2.5">
        <input
          type="checkbox"
          checked={saved}
          onChange={(event) => setSaved(event.currentTarget.checked)}
        />
        I Saved My Recovery Key
      </label>
      <Problem text={problem} />
      <Button
        variant="primary"
        disabled={!saved || busy}
        onClick={() => void run(() => onSaved(recovery))}
      >
        {action}
      </Button>
    </div>
  );
};
