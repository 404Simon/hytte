import { Search } from "lucide-react";

import { useTexts } from "../texts";
import { openSearch } from "./use-search";

export function SearchButton({ className }: { className: string }) {
  const { search } = useTexts();
  return (
    <button type="button" aria-label={search.title} onClick={openSearch} className={className}>
      <Search size={20} />
    </button>
  );
}
