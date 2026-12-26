import type { Day } from "../time/days";
import { type Block, placeInColumns } from "../wasm/hytte_wasm";
import { type Occurrence, withOccurrences } from "./occurrences";

export type PlacedBlock = Block & { occurrence: Occurrence };

export function blocksOn(day: Day, occurrences: Occurrence[]): PlacedBlock[] {
  return withOccurrences(placeInColumns(occurrences, day), occurrences);
}
