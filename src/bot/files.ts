// Loads the Hard bot's files, and saves each one in the browser. So a table is downloaded
// only once, and works without a connection from then on, even after a refresh.

const STORE = "fox-mini-hard-bot";

// Undefined if the browser doesn't let the app save files. Then it loads them every time.
async function open(): Promise<Cache | undefined> {
  try {
    return await caches.open(STORE);
  } catch {
    return undefined;
  }
}

export async function load(url: string): Promise<Response> {
  const store = await open();
  const saved = await store?.match(url).catch(() => undefined);
  // In the published app, a file with new contents also has a new name, so a saved one is
  // never out of date. The dev server keeps the names, so there it's only for when the
  // server doesn't answer.
  if (saved && import.meta.env.PROD) return saved;
  let response: Response;
  try {
    response = await fetch(url);
  } catch (error) {
    if (saved) return saved;
    throw error;
  }
  // Nothing waits for the saving, and the game goes on if it fails, say on a full disk.
  if (response.ok) store?.put(url, response.clone()).catch(() => {});
  return response;
}

// Deletes what an earlier version of the app saved. `current` has the addresses in use.
export async function tidy(current: string[]): Promise<void> {
  const store = await open();
  if (!store) return;
  const keep = new Set(current.map((url) => new URL(url, self.location.href).href));
  for (const request of await store.keys()) {
    if (!keep.has(request.url)) await store.delete(request);
  }
}
