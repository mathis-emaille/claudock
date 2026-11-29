// Prepares a release: sets the version everywhere, commits, creates the annotated
// tag and pushes. The tag push starts the CI (.github/workflows/release.yml),
// approved from here, which builds, signs and publishes.
// Usage: npm run release -- 0.2.0 [--notes "Text"]
import { execFileSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";
import { approveRelease } from "./approve-release.mjs";

const args = process.argv.slice(2);
const version = args.find((a) => /^\d+\.\d+\.\d+$/.test(a));
const notesAt = args.indexOf("--notes");
const notes = notesAt >= 0 ? args[notesAt + 1] : `Claudock ${version}`;
if (!version) {
  console.error('Usage: npm run release -- <x.y.z> [--notes "..."]');
  process.exit(1);
}
const git = (...a) => execFileSync("git", a, { stdio: "inherit" });
const out = (...a) => execFileSync("git", a).toString().trim();

if (out("status", "--porcelain")) {
  console.error("The repository has uncommitted changes: commit them first.");
  process.exit(1);
}
if (out("branch", "--show-current") !== "main") {
  console.error("Releases are made from main.");
  process.exit(1);
}
if (out("tag", "-l", `v${version}`)) {
  console.error(`Tag v${version} already exists.`);
  process.exit(1);
}

const editJson = (path, edit) => {
  const o = JSON.parse(readFileSync(path, "utf8"));
  edit(o);
  writeFileSync(path, JSON.stringify(o, null, 2) + "\n");
};
editJson("package.json", (o) => (o.version = version));
editJson("src-tauri/tauri.conf.json", (o) => (o.version = version));
const cargo = "src-tauri/Cargo.toml";
writeFileSync(cargo, readFileSync(cargo, "utf8").replace(/^version = ".*"$/m, `version = "${version}"`));
const lock = "src-tauri/Cargo.lock";
writeFileSync(lock, readFileSync(lock, "utf8").replace(/(name = "claudock"\r?\nversion = ")[^"]*"/, `$1${version}"`));

const files = ["package.json", "src-tauri/tauri.conf.json", cargo, lock];
if (out("status", "--porcelain", "--", ...files)) git("commit", "-s", "-m", `Chore: release v${version}`, "--", ...files);
// Release notes travel in the annotated tag message: the CI reads them back.
git("tag", "-a", `v${version}`, "-m", notes);
git("push", "origin", "main", `v${version}`);
// The "release" environment requires a reviewer's approval: give it with the current gh account.
console.log(`\nv${version} pushed, build running: ${await approveRelease(`v${version}`)}`);
