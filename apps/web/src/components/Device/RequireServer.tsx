import { describe } from "@web/api/client";
import { chooseServer } from "@web/api/device";
import { AuthCard } from "@web/components/Auth/AuthCard";
import Button from "@web/components/Button/Button";
import { Field } from "@web/components/Form/Field";
import { Problem } from "@web/components/Form/Problem";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { DefaultLoading } from "@web/components/Suspense/DefaultLoading";
import { DEVICE_URL } from "@web/config";
import { useChangeDevice, useDevice } from "@web/hooks/useDevice";
import { type FC, useState } from "react";
import { Outlet } from "react-router-dom";

/** A native app first has to know its server. */
export const RequireServer: FC = () => {
  const device = useDevice();
  if (DEVICE_URL === undefined || device.data?.server) return <Outlet />;
  if (device.isPending) return <DefaultLoading />;
  return <ChooseServer />;
};

const ChooseServer: FC = () => {
  const choose = useChangeDevice(chooseServer, { quiet: true });
  const [address, setAddress] = useState("");
  return (
    <AuthCard title="Connect to Your Server">
      <PageTitle page="Connect" />
      <form
        className="flex flex-col gap-4"
        onSubmit={(event) => {
          event.preventDefault();
          choose.mutate(address);
        }}
      >
        <Field
          label="Server Address"
          name="address"
          inputMode="url"
          autoCapitalize="none"
          autoComplete="url"
          spellCheck={false}
          placeholder="https://music.example.com"
          hint="The address you open Homebeats at in a browser."
          value={address}
          onChange={(event) => setAddress(event.currentTarget.value)}
          required
        />
        {address.trim().toLowerCase().startsWith("http://") && (
          <p className="text-sm text-muted">
            This connection is not encrypted. Use it only in a network you trust.
          </p>
        )}
        <Button type="submit" variant="primary" className="w-full" disabled={choose.isPending}>
          {choose.isPending ? "Connecting" : "Connect"}
        </Button>
        <Problem text={choose.error && describe(choose.error)} />
      </form>
    </AuthCard>
  );
};
