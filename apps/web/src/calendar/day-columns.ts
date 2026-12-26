import type { Day } from "../time/days";
import { type Block, placeInColumns } from "../wasm/hytte_wasm";
import { arrange, type Occurrence } from "./occurrences";

export type PlacedBlock = Block & { occurrence: Occurrence };

export function blocksOn(day: Day, occurrences: Occurrence[]): PlacedBlock[] {
  return arrange(occurrences, (seen) => placeInColumns(seen, day));
}
