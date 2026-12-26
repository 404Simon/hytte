import type { Day } from "../time/days";
import { type Place, placeInLanes } from "../wasm/hytte_wasm";
import type { Occurrence } from "./occurrences";

export interface Placed extends Place {
  occurrence: Occurrence;
}

export function lanesOf(occurrences: Occurrence[], first: Day, columns: number): Placed[] {
  return placeInLanes(occurrences, first, columns).flatMap((place) => {
    const occurrence = occurrences[place.index];
    return occurrence === undefined ? [] : [{ ...place, occurrence }];
  });
}
