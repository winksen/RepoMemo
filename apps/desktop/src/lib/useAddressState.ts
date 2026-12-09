import { useCallback, useState } from "react";

/** The value of `key` in the address (`?key=`), or `fallback` when it is absent. */
export function readAddressValue(key: string, fallback: string, search: string = window.location.search): string {
  return new URLSearchParams(search).get(key) ?? fallback;
}

/** Writes `key` into the address, replacing the entry (so Back leaves the page, not each filter); a value equal to the fallback leaves the address clean. */
export function writeAddressValue(key: string, value: string, fallback: string): void {
  const parameters = new URLSearchParams(window.location.search);
  if (value === fallback) parameters.delete(key); else parameters.set(key, value);
  const query = parameters.toString();
  window.history.replaceState(window.history.state, "", `${window.location.pathname}${query ? `?${query}` : ""}${window.location.hash}`);
}

/**
 * A piece of page state that lives in the address, so a reload or a pasted link keeps it. Used for the filters of the System
 * lists. It reads the address once, when the page opens; the setter updates both the state and the address.
 */
export function useAddressState(key: string, fallback: string): [string, (value: string) => void] {
  const [value, setValue] = useState(() => readAddressValue(key, fallback));
  const set = useCallback((next: string) => {
    setValue(next);
    writeAddressValue(key, next, fallback);
  }, [key, fallback]);
  return [value, set];
}

/** The same for a yes or no, written as `1`. */
export function useAddressFlag(key: string, fallback: boolean): [boolean, (value: boolean) => void] {
  const [value, set] = useAddressState(key, fallback ? "1" : "0");
  return [value === "1", (next) => set(next ? "1" : "0")];
}
