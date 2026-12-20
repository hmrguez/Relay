const assert = require("node:assert/strict");
const test = require("node:test");
const { releaseTag, checkTag } = require("./release.cjs");

test("first release and unrelated tags", () => {
  assert.equal(releaseTag("0.1.0", []), "v0.1.0");
  assert.equal(releaseTag("0.1.0", ["nightly"]), "v0.1.0");
  assert.throws(() => releaseTag("oops", []), /Invalid Cargo version/);
});

test("only publish above all releases, regardless of order or v prefix", () => {
  assert.equal(releaseTag("1.10.0", ["v1.9.9"]), "v1.10.0");
  assert.equal(releaseTag("1.9.9", ["1.0.0", "v1.10.0"]), null);
  assert.equal(releaseTag("1.0.0", ["1.0.0"]), null);
  assert.equal(releaseTag("1.0.0+build.2", ["v1.0.0+build.1"]), null);
});

test("prerelease ordering follows SemVer", () => {
  assert.equal(releaseTag("1.0.0-rc.2", ["v1.0.0-rc.10"]), null);
  assert.equal(releaseTag("1.0.0-rc.1", ["v1.0.0"]), null);
  assert.equal(releaseTag("1.0.0", ["v1.0.0-rc.1"]), "v1.0.0");
});

test("reuse an existing tag only for the same commit", () => {
  const api = (path) => {
    if (path === "git/matching-refs/tags/v1.0.0") return ["refs/tags/v1.0.0"];
    if (path === "commits/refs/tags/v1.0.0") return ["abc"];
    assert.fail(path);
  };
  checkTag("v1.0.0", "abc", api);
  assert.throws(() => checkTag("v1.0.0", "def", api), /already points to abc/);
  checkTag("v1.0.0", "def", () => ["refs/tags/v1.0.0-rc.1"]);
});
