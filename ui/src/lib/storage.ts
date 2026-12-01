// localStorage can be missing or throw (private mode, blocked site data). Remembering things is a
// convenience, so failures are ignored and callers get `null`.

export function load(key: string): string | null {
  try {
    return localStorage.getItem(key);
  } catch {
    return null;
  }
}

export function save(key: string, value: string) {
  try {
    localStorage.setItem(key, value);
  } catch {
    // Not remembered this time; nothing else depends on it.
  }
}
