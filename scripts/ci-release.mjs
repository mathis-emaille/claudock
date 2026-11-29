// Builds, signs and publishes the version in package.json (run by the CI on a vX.Y.Z tag).
// Produces the NSIS installer, its updater signature and latest.json.
// Needs TAURI_SIGNING_PRIVATE_KEY(_PASSWORD) and an authenticated gh (GH_TOKEN in CI).
import { execSync } from "node:child_process";
import { copyFileSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const REPO = "mathis-emaille/claudock";
const version = JSON.parse(readFileSync("package.json", "utf8")).version;
const tag = `v${version}`;
if (!process.env.TAURI_SIGNING_PRIVATE_KEY) throw new Error("TAURI_SIGNING_PRIVATE_KEY is missing");
// A secret read from a file keeps its trailing newline, which would break the password.
process.env.TAURI_SIGNING_PRIVATE_KEY_PASSWORD = (process.env.TAURI_SIGNING_PRIVATE_KEY_PASSWORD ?? "").trim();
const sh = (c) => execSync(c, { stdio: "inherit" });
const notes = execSync(`git tag -l --format=%(contents) ${tag}`).toString().trim() || `Claudock ${version}`;

// The release config adds the signed updater artifacts (needs the signing key).
sh("npx tauri build --config src-tauri/tauri.release.conf.json");

const target = JSON.parse(execSync("cargo metadata --format-version 1 --no-deps", { cwd: "src-tauri" })).target_directory;
const bundle = join(target, "release", "bundle", "nsis");
const out = join(target, "release-out");
mkdirSync(out, { recursive: true });
const exe = `Claudock_${version}_x64-setup.exe`;
for (const f of [exe, `${exe}.sig`]) copyFileSync(join(bundle, f), join(out, f));

const latest = {
  version,
  notes,
  pub_date: new Date().toISOString(),
  platforms: {
    "windows-x86_64": {
      signature: readFileSync(join(out, `${exe}.sig`), "utf8"),
      url: `https://github.com/${REPO}/releases/download/${tag}/${exe}`,
    },
  },
};
writeFileSync(join(out, "latest.json"), JSON.stringify(latest, null, 2));
writeFileSync(join(out, "notes.md"), notes + "\n");

const assets = [exe, `${exe}.sig`, "latest.json"].map((f) => `"${join(out, f)}"`).join(" ");
sh(`gh release create ${tag} --repo ${REPO} --verify-tag --title "Claudock ${version}" --notes-file "${join(out, "notes.md")}" ${assets}`);
console.log(`\n${tag} published: https://github.com/${REPO}/releases/tag/${tag}`);
