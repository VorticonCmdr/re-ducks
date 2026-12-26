// What stays between visits, in this browser only: the player's data files, settings and saved games.

export interface EggFile {
  name: string;
  data: Uint8Array;
}

/** Files the game writes and reads itself */
export const isGameFile = (name: string): boolean => /^(SETTINGS\.DAT|GAME[1-5]\.SG)$/i.test(name);

const PREFIX = "ducks/";

/** Settings and saved games are small. localStorage has them written before the page can close. */
export const files = {
  names: (): string[] =>
    attempt([], () =>
      Object.keys(localStorage)
        .filter((k) => k.startsWith(PREFIX))
        .map((k) => k.slice(PREFIX.length))
        .sort(),
    ),
  read: (name: string): Uint8Array | undefined =>
    attempt(undefined, () => {
      const text = localStorage.getItem(PREFIX + name);
      return text === null ? undefined : Uint8Array.from(atob(text), (c) => c.charCodeAt(0));
    }),
  /** False if the browser does not keep it */
  write: (name: string, data: Uint8Array): boolean =>
    attempt(false, () => {
      localStorage.setItem(PREFIX + name, btoa(String.fromCharCode(...data)));
      return true;
    }),
  remove: (name: string): void => attempt(undefined, () => localStorage.removeItem(PREFIX + name)),
};

/** Storage can be forbidden, full or damaged. The game goes on without. */
function attempt<T>(otherwise: T, f: () => T): T {
  try {
    return f();
  } catch (error) {
    console.warn("Storage:", error);
    return otherwise;
  }
}

function database(): Promise<IDBDatabase> {
  return new Promise((done, failed) => {
    const open = indexedDB.open("ducks", 1);
    open.onupgradeneeded = () => open.result.createObjectStore("eggs", { keyPath: "name" });
    open.onsuccess = () => done(open.result);
    open.onerror = () => failed(open.error);
  });
}

async function eggs<T>(mode: IDBTransactionMode, what: (store: IDBObjectStore) => IDBRequest<T>): Promise<T> {
  const db = await database();
  try {
    return await new Promise((done, failed) => {
      const change = db.transaction("eggs", mode);
      const request = what(change.objectStore("eggs"));
      change.oncomplete = () => done(request.result);
      change.onerror = change.onabort = () => failed(change.error);
    });
  } finally {
    db.close();
  }
}

export const eggFiles = {
  all: (): Promise<EggFile[]> => eggs("readonly", (s) => s.getAll()),
  write: (egg: EggFile): Promise<unknown> => eggs("readwrite", (s) => s.put(egg)),
  remove: (name: string): Promise<unknown> => eggs("readwrite", (s) => s.delete(name)),
};
