import path from "node:path";
import { pluginReact } from "@rsbuild/plugin-react";
import { defineConfig } from "@rstest/core";

const packages = path.join(import.meta.dirname, "../../packages");

// Tests run in Node: they cover code that needs no page.
export default defineConfig({
  plugins: [pluginReact()],
  resolve: {
    alias: {
      "@web": path.join(import.meta.dirname, "src"),
      "@contracts": path.join(packages, "contracts/ts"),
      "#pkg/rsauth_vault_wasm.js": path.join(packages, "vault/pkg/rsauth_vault_wasm.js"),
    },
  },
});
