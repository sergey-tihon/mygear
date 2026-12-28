import commonjs from "@rollup/plugin-commonjs";
import nodeResolve from "@rollup/plugin-node-resolve";
import swc from "@rollup/plugin-swc";

export default {
  input: "src/index.ts",
  output: {
    dir: "dist",
    format: "es",
    sourcemap: true,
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
    swc({
      include: "src/**/*.ts",
      swc: { jsc: { target: "es2022", parser: { syntax: "typescript" } }, sourceMaps: true },
    }),
    nodeResolve({ browser: true, preferBuiltins: false }),
    // Ajv standalone ESM still uses require() for a few runtime helpers.
    // Bundle those helpers, not Ajv's runtime schema compiler.
    commonjs({ transformMixedEsModules: true }),
  ],
};
