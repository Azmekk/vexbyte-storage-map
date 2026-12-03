import { useCallback, useEffect, useRef, useState } from "react";
import { openInDefaultBrowser } from "@/lib/backend/externalLinks";
import { checkForUpdate } from "@/lib/backend/updates";
import { isCurrentPlatformKnown } from "@/lib/platform/currentPlatform";
import { shouldOfferUpdate, UPDATE_CHECK_INTERVAL_MILLISECONDS } from "./updateCheckDecisions";
import { changelogUrlForVersion, DOWNLOAD_PAGE_URL } from "./updateLinks";
import { readSkippedUpdateVersion, storeSkippedUpdateVersion } from "./updateStorage";

/** The newest release when it is newer than this build, otherwise `null`. */
async function findNewerVersion(): Promise<string | null> {
  if (!isCurrentPlatformKnown()) {
    return null;
  }
  const availableUpdate = await checkForUpdate();
  return availableUpdate?.latestVersion ?? null;
}

let startupCheck: Promise<string | null> | null = null;

/** The check on launch, shared so a remount (React's strict mode runs effects twice) asks once. */
function findNewerVersionAtStartup(): Promise<string | null> {
  if (startupCheck === null) {
    startupCheck = findNewerVersion();
  }
  return startupCheck;
}

function openPageSilently(url: string): void {
  openInDefaultBrowser(url).catch((error: unknown) => {
    console.error("Could not open the page in the browser.", error);
  });
}

export type UpdateCheck = {
  /** The version the dialog offers; `null` while there is nothing to show. */
  availableVersion: string | null;
  openDownloadPage: () => void;
  openWhatsNew: () => void;
  remindLater: () => void;
  skipThisVersion: () => void;
};

/**
 * Asks once on startup, then every 10 minutes, whether a newer version exists; failures stay
 * silent. The dialog offers it unless the user skipped that version, or already closed the dialog
 * for it since the app started. The browser opens only on a button press.
 */
export function useUpdateCheck(): UpdateCheck {
  const [availableVersion, setAvailableVersion] = useState<string | null>(null);
  const dismissedVersionRef = useRef<string | null>(null);

  useEffect(() => {
    let isMounted = true;

    const offerNewerVersion = (check: Promise<string | null>) => {
      check
        .then((latestVersion) => {
          if (
            isMounted &&
            latestVersion !== null &&
            shouldOfferUpdate(
              latestVersion,
              readSkippedUpdateVersion(),
              dismissedVersionRef.current,
            )
          ) {
            setAvailableVersion(latestVersion);
          }
        })
        .catch(() => {
          // Offline or rate limited: the next check tries again.
        });
    };

    offerNewerVersion(findNewerVersionAtStartup());
    const intervalId = window.setInterval(
      () => offerNewerVersion(findNewerVersion()),
      UPDATE_CHECK_INTERVAL_MILLISECONDS,
    );
    return () => {
      isMounted = false;
      window.clearInterval(intervalId);
    };
  }, []);

  const closeForThisSession = useCallback(() => {
    dismissedVersionRef.current = availableVersion;
    setAvailableVersion(null);
  }, [availableVersion]);

  const openDownloadPage = useCallback(() => {
    openPageSilently(DOWNLOAD_PAGE_URL);
    closeForThisSession();
  }, [closeForThisSession]);

  const openWhatsNew = useCallback(() => {
    if (availableVersion !== null) {
      openPageSilently(changelogUrlForVersion(availableVersion));
    }
  }, [availableVersion]);

  const skipThisVersion = useCallback(() => {
    if (availableVersion !== null) {
      storeSkippedUpdateVersion(availableVersion);
    }
    closeForThisSession();
  }, [availableVersion, closeForThisSession]);

  return {
    availableVersion,
    openDownloadPage,
    openWhatsNew,
    remindLater: closeForThisSession,
    skipThisVersion,
  };
}
