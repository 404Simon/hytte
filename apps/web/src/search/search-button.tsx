import { Search } from "lucide-react";

import { useTexts } from "../texts";
import { openSearch } from "./use-search";

interface Props {
  className: string;
  label?: boolean;
}

export function SearchButton({ className, label = false }: Props) {
  const { search } = useTexts();
  return (
    <button type="button" aria-label={search.title} onClick={openSearch} className={className}>
      <Search size={label ? 22 : 20} />
      {label && search.title}
    </button>
  );
}
