import { useSyncExternalStore } from "react";

function subscribe(onChange: () => void) {
  window.addEventListener("hashchange", onChange);
  return () => window.removeEventListener("hashchange", onChange);
}

// The end of the address, from the # on. It says which page to show, so plain links
// and the browser's Back button move between the pages without a reload.
export function useHash(): string {
  return useSyncExternalStore(subscribe, () => window.location.hash);
}
