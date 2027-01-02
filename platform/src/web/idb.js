// The saved copy of the file tree: one object store, one entry per path.
// A folder is `{ dir: true }`, a file `{ data: Uint8Array, modified: milliseconds }`.

const NAME = "sonicthesia";
const STORE = "files";
const VERSION = 1;

let db = null;
let askedToPersist = false;

const named = (error) => (error && error.name) || "UnknownError";

/** Rejects with the error's name. `blocked` and `replaced` are told what happens. */
export function idb_open(blocked, replaced) {
  return new Promise((resolve, reject) => {
    let request;
    try {
      request = indexedDB.open(NAME, VERSION);
    } catch (error) {
      reject(named(error));
      return;
    }
    request.onupgradeneeded = () => {
      if (!request.result.objectStoreNames.contains(STORE)) {
        request.result.createObjectStore(STORE);
      }
    };
    request.onblocked = () => blocked();
    request.onerror = () => reject(named(request.error));
    request.onsuccess = () => {
      db = request.result;
      // A newer page wants to change the layout: let it, and stop writing.
      db.onversionchange = () => {
        db.close();
        db = null;
        replaced();
      };
      resolve();
    };
  });
}

/** Resolves with `[path, data or null for a folder, modified]` for every entry. */
export function idb_load() {
  return new Promise((resolve, reject) => {
    const entries = [];
    const transaction = db.transaction(STORE, "readonly");
    const request = transaction.objectStore(STORE).openCursor();
    request.onsuccess = () => {
      const cursor = request.result;
      if (!cursor) return;
      const { key, value } = cursor;
      if (typeof key === "string" && value && value.dir === true) {
        entries.push([key, null, 0]);
      } else if (typeof key === "string" && value && value.data instanceof Uint8Array) {
        entries.push([key, value.data, Number(value.modified) || 0]);
      } else {
        reject("DataError");
        transaction.abort();
        return;
      }
      cursor.continue();
    };
    transaction.oncomplete = () => resolve(entries);
    transaction.onerror = () => reject(named(transaction.error));
    transaction.onabort = () => reject(named(transaction.error));
  });
}

/**
 * Applies `[path, data, modified]` entries in ONE transaction: data `undefined` removes the
 * path, `null` makes a folder. Everything is queued before this returns, so that a page on
 * its way out has handed it over.
 */
export function idb_apply(entries) {
  return new Promise((resolve, reject) => {
    let transaction;
    try {
      transaction = db.transaction(STORE, "readwrite");
      const store = transaction.objectStore(STORE);
      for (const [path, data, modified] of entries) {
        if (data === undefined) store.delete(path);
        else if (data === null) store.put({ dir: true }, path);
        else store.put({ data, modified }, path);
      }
      transaction.commit?.();
    } catch (error) {
      try {
        transaction?.abort();
      } catch {
        // Already over.
      }
      reject(named(error));
      return;
    }
    transaction.oncomplete = () => {
      if (!askedToPersist) {
        askedToPersist = true;
        navigator.storage?.persist?.().catch(() => {});
      }
      resolve();
    };
    transaction.onabort = () => reject(named(transaction.error));
  });
}
