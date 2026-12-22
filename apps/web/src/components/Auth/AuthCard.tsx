import icon from "@web/assets/images/icon.svg";
import { ServerButton } from "@web/components/Device/ServerButton";
import type { FC, ReactNode } from "react";

/** The frame of the screens before sign-in. */
export const AuthCard: FC<{ title: string; children: ReactNode }> = ({ title, children }) => (
  <main className="flex min-h-dvh items-center justify-center bg-canvas p-4">
    <div className="w-full max-w-sm rounded-lg border border-line bg-surface p-7">
      <img src={icon} alt="Homebeats" className="mb-4 size-12" />
      <h1 className="page-heading mb-5">{title}</h1>
      {children}
      <ServerButton className="mt-5" />
    </div>
  </main>
);
