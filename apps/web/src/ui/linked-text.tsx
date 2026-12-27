import { Fragment } from "react";

import { ExternalLink } from "./external-link";

const PARTS = /(.*?)(https?:\/\/[^\s<>()"]*[^\s<>()".,;:!?]|$)/gs;

export function LinkedText({ children }: { children: string }) {
  return [...children.matchAll(PARTS)].map(({ index, 1: text, 2: url = "" }) => (
    <Fragment key={index}>
      {text}
      {url !== "" && (
        <ExternalLink href={url} className="underline">
          {url}
        </ExternalLink>
      )}
    </Fragment>
  ));
}
