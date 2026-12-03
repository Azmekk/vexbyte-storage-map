import { describe, expect, it } from "vitest";
import { compareVersions } from "./compareVersions";
import { describeVersionChangeSinceLastRun, shouldOfferUpdate } from "./updateCheckDecisions";
import { changelogUrlForVersion, DOWNLOAD_PAGE_URL } from "./updateLinks";

describe("compareVersions", () => {
  it("compares each component as a number", () => {
    expect(compareVersions("0.10.0", "0.9.0")).toBeGreaterThan(0);
    expect(compareVersions("0.1.3", "0.1.4")).toBeLessThan(0);
    expect(compareVersions("1.2.3", "1.2.3")).toBe(0);
  });

  it("treats missing components as zero and ignores a v prefix and suffixes", () => {
    expect(compareVersions("1.2", "1.2.0")).toBe(0);
    expect(compareVersions("v0.2.0", "0.2.0")).toBe(0);
    expect(compareVersions("0.2.0-beta.1", "0.2.0")).toBe(0);
  });

  it("returns null for something that is not a version", () => {
    expect(compareVersions("nightly", "0.1.0")).toBeNull();
    expect(compareVersions("0.1.0", "")).toBeNull();
    expect(compareVersions("1..2", "1.0.2")).toBeNull();
  });
});

describe("shouldOfferUpdate", () => {
  it("offers every version except the one the user skipped", () => {
    expect(shouldOfferUpdate("0.2.0", null, null)).toBe(true);
    expect(shouldOfferUpdate("0.2.0", "0.2.0", null)).toBe(false);
    expect(shouldOfferUpdate("0.3.0", "0.2.0", null)).toBe(true);
  });

  it("does not offer again a version closed since the app started, but offers a newer one", () => {
    expect(shouldOfferUpdate("0.2.0", null, "0.2.0")).toBe(false);
    expect(shouldOfferUpdate("v0.2.0", null, "0.2.0")).toBe(false);
    expect(shouldOfferUpdate("0.2.1", null, "0.2.0")).toBe(true);
  });
});

describe("describeVersionChangeSinceLastRun", () => {
  it("only records the version on a first run", () => {
    expect(describeVersionChangeSinceLastRun(null, "0.2.0")).toEqual({ kind: "firstRun" });
  });

  it("reports an update when the version went up", () => {
    expect(describeVersionChangeSinceLastRun("0.1.3", "0.2.0")).toEqual({
      kind: "updated",
      version: "0.2.0",
    });
  });

  it("stays quiet for the same, an older or an unreadable version", () => {
    expect(describeVersionChangeSinceLastRun("0.2.0", "0.2.0")).toEqual({ kind: "unchanged" });
    expect(describeVersionChangeSinceLastRun("0.3.0", "0.2.0")).toEqual({ kind: "unchanged" });
    expect(describeVersionChangeSinceLastRun("garbage", "0.2.0")).toEqual({ kind: "unchanged" });
  });
});

describe("update links", () => {
  it("point at the app's website", () => {
    expect(DOWNLOAD_PAGE_URL).toBe("https://storagemap.vexbyte.com/");
    expect(changelogUrlForVersion("0.2.0")).toBe("https://storagemap.vexbyte.com/changelog/#0.2.0");
  });
});
