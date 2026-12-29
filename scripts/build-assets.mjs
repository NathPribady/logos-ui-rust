// Builds what the crate embeds: the script (assets/logos-ui*.js) and the stylesheet (assets/logos-ui.css).
//
//   node scripts/build-assets.mjs                      script, and the server additions of the stylesheet
//   node scripts/build-assets.mjs --react ../logos-ui-react   also take the base stylesheet from a build of the React library
//
// The stylesheet is the React library's own (dist/styles.css), followed by the few rules in web/server.css
// that only server-rendered markup needs. The two parts are separated by a marker comment.
import { build, transform } from "esbuild";
import { gzipSync } from "node:zlib";
import { existsSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";

const args = process.argv.slice(2);
const reactDir = args.includes("--react") ? args[args.indexOf("--react") + 1] : null;
const MARK = "/*! Additions for server-rendered markup */";

// One small entry script, a shared core, and one file per kind of component, fetched only by pages that use it.
const parts = [...readFileSync("web/index.js", "utf8").matchAll(/import\("\.\/([a-z-]+)\.js"\)/g)].map((m) => m[1]);
for (const file of readdirSync("assets")) if (/^logos-ui.*\.js$/.test(file)) rmSync(`assets/${file}`);
await build({
  entryPoints: { "logos-ui": "web/index.js", ...Object.fromEntries(parts.map((p) => [`logos-ui-${p}`, `web/${p}.js`])) },
  bundle: true,
  splitting: true,
  format: "esm",
  target: "es2020",
  minify: true,
  legalComments: "inline",
  // LogosUI.version is the crate's.
  define: { VERSION: JSON.stringify(readFileSync("Cargo.toml", "utf8").match(/^version = "(.+)"/m)[1]) },
  outdir: "assets",
  // web/core.js is what the parts share; esbuild writes shared code to a chunk, named here.
  chunkNames: "logos-ui-core",
  logLevel: "warning",
});
let base;
if (reactDir) {
  const file = `${reactDir}/dist/styles.css`;
  if (!existsSync(file)) throw new Error(`${file} not found: run "npm run build" in the React library first`);
  base = readFileSync(file, "utf8").trim();
} else {
  base = readFileSync("assets/logos-ui.css", "utf8").split(MARK)[0].trim();
}
const { code } = await transform(readFileSync("web/server.css", "utf8"), { loader: "css", minify: true, legalComments: "inline" });
writeFileSync("assets/logos-ui.css", `${base}\n${code.trim()}\n`);

// The crate embeds every file in assets/: keep its list in step.
const rs = readFileSync("src/assets.rs", "utf8");
const rows = readdirSync("assets")
  .filter((f) => /^logos-ui-.*\.js$/.test(f))
  .sort()
  .map((f) => `    Asset { name: "${f}", content_type: SCRIPT, body: include_str!("../assets/${f}") },`);
const next = rs.replace(/(    \/\/ <parts>\n)[\s\S]*?(    \/\/ <\/parts>)/, `$1${rows.join("\n")}\n$2`);
if (next !== rs) writeFileSync("src/assets.rs", next);

// What each file costs a visitor, for the table in the installation guide.
const sizes = Object.fromEntries(readdirSync("assets").sort().map((file) => [file, gzipSync(readFileSync(`assets/${file}`), { level: 9 }).length]));
writeFileSync("docs/data/sizes.json", `${JSON.stringify(sizes, null, 2)}\n`);
for (const [file, bytes] of Object.entries(sizes)) console.log(`${file.padEnd(24)} ${(bytes / 1024).toFixed(1)} kB gzipped`);
