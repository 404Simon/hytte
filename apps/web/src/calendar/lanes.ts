import type { Day } from "../time/days";
import { type Place, placeInLanes } from "../wasm/hytte_wasm";
import { arrange, type Occurrence } from "./occurrences";

export type Placed = Place & { occurrence: Occurrence };

export function lanesOf(occurrences: Occurrence[], first: Day, columns: number): Placed[] {
  return arrange(occurrences, (seen) => placeInLanes(seen, first, columns));
}
