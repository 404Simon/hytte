export function keysOf<T extends string>(record: Partial<Record<T, unknown>>): T[] {
  return Object.keys(record).filter((key): key is T => key in record);
}
