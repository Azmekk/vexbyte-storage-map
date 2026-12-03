import { compareVersions } from "./compareVersions";

/** How often the app asks GitHub again while it stays open, after the check on launch. */
export const UPDATE_CHECK_INTERVAL_MILLISECONDS = 10 * 60 * 1000;

/**
 * Whether to show the update dialog for `latestVersion`: not for the version the user skipped,
 * nor for the one they already closed the dialog for since the app started.
 */
export function shouldOfferUpdate(
  latestVersion: string,
  skippedVersion: string | null,
  dismissedVersion: string | null,
): boolean {
  return [skippedVersion, dismissedVersion].every(
    (version) => version === null || compareVersions(latestVersion, version) !== 0,
  );
}

export type VersionChangeSinceLastRun =
  | { kind: "firstRun" }
  | { kind: "unchanged" }
  | { kind: "updated"; version: string };

/**
 * What changed since the app last ran: a first install (nothing stored), the same or an older
 * version, or an update to `currentVersion`.
 */
export function describeVersionChangeSinceLastRun(
  lastSeenVersion: string | null,
  currentVersion: string,
): VersionChangeSinceLastRun {
  if (lastSeenVersion === null) {
    return { kind: "firstRun" };
  }

  const comparison = compareVersions(currentVersion, lastSeenVersion);
  return comparison !== null && comparison > 0
    ? { kind: "updated", version: currentVersion }
    : { kind: "unchanged" };
}
