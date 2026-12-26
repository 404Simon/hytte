import { writeFile } from "node:fs/promises";

import openapiTS, { astToString, type SchemaObject } from "openapi-typescript";
import ts from "typescript";

import document from "../../../openapi.json" with { type: "json" };

const SOURCE = new URL("../../../openapi.json", import.meta.url);
const TARGET = new URL("../src/api/schema.d.ts", import.meta.url);
const COMPONENTS = "#/components/schemas/";
const FORMATS = new Map([
  ["date", "Day"],
  ["local-date-time", "Moment"],
]);

const ids = Object.keys(document.components.schemas).filter((name) => name.endsWith("Id"));

function distinctType({ format = "" }: SchemaObject, path = ""): string | undefined {
  return FORMATS.get(format) ?? ids.find((id) => path === COMPONENTS + id);
}

const nodes = await openapiTS(SOURCE, {
  inject: [...FORMATS.values(), ...ids]
    .map((name) => `export declare enum ${name} { One = "${name} 1", Other = "${name} 2" }\n`)
    .join(""),
  transform(schema, { path }) {
    const name = distinctType(schema, path);
    return name === undefined ? undefined : ts.factory.createTypeReferenceNode(name);
  },
});

await writeFile(TARGET, astToString(nodes));
