import { useTexts } from "../texts";
import { useImport } from "./use-import";

export function ImportButton() {
  const { imports } = useTexts();
  const importFiles = useImport();
  return (
    <label className="mt-1 inline-block cursor-pointer rounded-md font-semibold text-accent-text hover:underline has-focus-visible:outline-2">
      {imports.open}
      <input
        type="file"
        multiple
        accept=".ics,.ical,.vcs,text/calendar"
        onChange={({ target }) => void importFiles(target.files ?? [])}
        className="sr-only"
      />
    </label>
  );
}
