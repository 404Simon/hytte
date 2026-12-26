import type { Day } from "../time/days";
import { type Place, placeInLanes } from "../wasm/hytte_wasm";
import { type Occurrence, withOccurrences } from "./occurrences";

export type Placed = Place & { occurrence: Occurrence };

export function lanesOf(occurrences: Occurrence[], first: Day, columns: number): Placed[] {
  return withOccurrences(placeInLanes(occurrences, first, columns), occurrences);
}
