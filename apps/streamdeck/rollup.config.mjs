import commonjs from "@rollup/plugin-commonjs";
import nodeResolve from "@rollup/plugin-node-resolve";
import terser from "@rollup/plugin-terser";
import swc from "@rollup/plugin-swc";
import path from "node:path";
import url from "node:url";
import { readFileSync } from "node:fs";

const isWatching = !!process.env.ROLLUP_WATCH;
const sdPlugin = "com.sergey-tihon.synapsed.sdPlugin";
const notices = new URL("../../THIRD-PARTY-NOTICES.txt", import.meta.url);

export default {
  input: "src/plugin.ts",
  output: {
    format: "es",
    file: `${sdPlugin}/bin/plugin.js`,
    sourcemap: isWatching,
    sourcemapPathTransform: (source, map) => url.pathToFileURL(path.resolve(path.dirname(map), source)).href,
  },
  plugins: [
    {
      name: "resolve-ts-extension",
      async resolveId(source, importer) {
        if (!importer || !source.endsWith(".js")) return;
        return (
          (await this.resolve(source, importer, { skipSelf: true })) ??
          this.resolve(`${source.slice(0, -3)}.ts`, importer, { skipSelf: true })
        );
      },
    },
    {
      name: "watch-manifest",
      buildStart() {
        this.addWatchFile(`${sdPlugin}/manifest.json`);
        this.addWatchFile(url.fileURLToPath(notices));
      },
    },
    swc({
      include: "src/**/*.ts",
      swc: { jsc: { target: "es2022", parser: { syntax: "typescript" } }, sourceMaps: isWatching },
    }),
    nodeResolve({ browser: false, exportConditions: ["node"], preferBuiltins: true }),
    commonjs(),
    !isWatching && terser(),
    {
      name: "emit-module-package-file",
      generateBundle() {
        this.emitFile({ fileName: "package.json", source: '{ "type": "module" }', type: "asset" });
        this.emitFile({ fileName: "THIRD-PARTY-NOTICES.txt", source: readFileSync(notices, "utf8"), type: "asset" });
      },
    },
  ],
};
