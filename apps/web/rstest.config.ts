import { pluginReact } from "@rsbuild/plugin-react";
import { defineConfig } from "@rstest/core";

// Tests run in Node: they cover code that needs no page.
export default defineConfig({
  plugins: [pluginReact()],
  resolve: { alias: { "@web": `${import.meta.dirname}/src` } },
});
