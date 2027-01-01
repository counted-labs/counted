// The store languages of marketing/store/locales.json, as each store script needs them.
// docs/plans/store-locales.md.

import { existsSync, readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

export const ROOT = fileURLToPath(new URL("..", import.meta.url));
export const LANGUAGES = JSON.parse(readFileSync(`${ROOT}/marketing/store/locales.json`, "utf8"));

export const fdroidDir = (fdroid) => `packages/mobile/fastlane/metadata/android/${fdroid}`;
export const androidListingDir = (fdroid) => `marketing/store/listing/play/${fdroid}`;
export const iosListingDir = (code) => `marketing/store/listing/ios/${code}`;

// Every listing language has its own release notes (store-check fails on a missing one); the en-US
// fallback only covers a language added before its first notes.
function notes(fdroid) {
    return existsSync(`${ROOT}/${fdroidDir(fdroid)}/changelogs`) ? fdroid : "en-US";
}

// A store code gets a listing folder of its own name when one exists (en-GB keeps the European
// section en-US, the rest-of-world listing, drops), else its language's.
function byStoreCode(store, listingDir, main) {
    return Object.fromEntries(Object.entries(LANGUAGES).flatMap(([lang, entry]) =>
        entry[store].map((code) => {
            const listing = existsSync(`${ROOT}/${listingDir(code)}`) ? listingDir(code) : listingDir(main(entry));
            return [code, { lang, listing, notes: notes(entry.fdroid) }];
        })));
}

export const PLAY_LOCALES = byStoreCode("play", androidListingDir, (entry) => entry.fdroid);
export const IOS_LOCALES = byStoreCode("ios", iosListingDir, (entry) => entry.ios[0]);
