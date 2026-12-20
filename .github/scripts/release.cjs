const { execFileSync } = require("node:child_process");
const { appendFileSync } = require("node:fs");
const semver = require("semver");

function releaseTag(version, publishedTags) {
  if (!semver.valid(version)) throw new Error(`Invalid Cargo version: ${version}`);
  const newerOrEqual = publishedTags.find(
    (tag) => semver.valid(tag) && semver.gte(tag, version),
  );
  return newerOrEqual ? null : `v${version}`;
}

function checkTag(tag, commit, api) {
  // GitHub ignores --target when the tag already exists.
  const refs = api(`git/matching-refs/tags/${tag}`, ".[].ref");
  if (refs.includes(`refs/tags/${tag}`)) {
    const [sha] = api(`commits/refs/tags/${tag}`, ".sha");
    if (sha !== commit) throw new Error(`${tag} already points to ${sha}`);
  }
}

if (require.main === module) {
  const { GITHUB_REPOSITORY, GITHUB_SHA, GITHUB_OUTPUT, VERSION } = process.env;
  function api(path, query) {
    const url = `repos/${GITHUB_REPOSITORY}/${path}`;
    const args = ["api", url, "--paginate", "--jq", query];
    return execFileSync("gh", args, { encoding: "utf8" }).trim().split("\n");
  }

  const tags = api("releases?per_page=100", ".[] | select(.draft == false) | .tag_name");
  const tag = releaseTag(VERSION, tags);
  if (tag) {
    checkTag(tag, GITHUB_SHA, api);
    const prerelease = Boolean(semver.prerelease(VERSION));
    appendFileSync(GITHUB_OUTPUT, `tag=${tag}\nprerelease=${prerelease}\n`);
  } else {
    console.log(`Skipping ${VERSION}. An equal or newer version is already published.`);
  }
}

module.exports = { releaseTag, checkTag };
