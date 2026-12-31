import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { load, tidy } from "./files.ts";

const PAGE = "https://example.com/fox/";
const TABLE = `${PAGE}2-0.bin`;

let saved: Map<string, Response>;
const server = vi.fn<(url: string) => Promise<Response>>();
const text = async (response: Promise<Response>) => (await response).text();

beforeEach(() => {
  saved = new Map();
  vi.stubGlobal("self", { location: { href: PAGE } });
  vi.stubGlobal("fetch", server);
  vi.stubGlobal("caches", {
    open: async () => ({
      match: async (url: string) => saved.get(url)?.clone(),
      put: async (url: string, response: Response) => void saved.set(url, response),
      keys: async () => [...saved.keys()].map((url) => ({ url })),
      delete: async ({ url }: { url: string }) => saved.delete(url),
    }),
  });
  server.mockReset().mockImplementation(async () => new Response("new"));
});
afterEach(() => {
  vi.unstubAllGlobals();
  vi.unstubAllEnvs();
});

test("downloads a file only once in the published app", async () => {
  vi.stubEnv("PROD", true);
  expect(await text(load(TABLE))).toBe("new");
  expect(await text(load(TABLE))).toBe("new");
  expect(server).toHaveBeenCalledTimes(1);
});

test("asks the dev server first, and uses the saved file if there's no answer", async () => {
  vi.stubEnv("PROD", false);
  saved.set(TABLE, new Response("old"));
  expect(await text(load(TABLE))).toBe("new");
  server.mockRejectedValue(new TypeError("Failed to fetch"));
  expect(await text(load(TABLE))).toBe("new");
  await expect(load(`${PAGE}3-1.bin`)).rejects.toThrow("Failed to fetch");
});

test("doesn't save an error page", async () => {
  server.mockResolvedValue(new Response("Not found", { status: 404 }));
  expect((await load(TABLE)).status).toBe(404);
  expect(saved.size).toBe(0);
});

test("loads files even if the browser can't save any", async () => {
  vi.stubGlobal("caches", undefined);
  expect(await text(load(TABLE))).toBe("new");
  await tidy([]);
});

test("deletes the files of an earlier version", async () => {
  saved.set(TABLE, new Response("current"));
  saved.set(`${PAGE}2-0-old.bin`, new Response("old"));
  await tidy(["2-0.bin"]);
  expect([...saved.keys()]).toEqual([TABLE]);
});
