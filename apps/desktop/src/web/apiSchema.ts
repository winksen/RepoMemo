import type { ApiDescription, ApiSchema } from "../lib/sharedApi";

export type ApiField = { name: string; type: string; required: boolean; description?: string };

const nameOf = (schema: ApiSchema) => schema.$ref?.split("/").pop();

/** A schema's type in a few words: `string`, `Task[]`, `integer or null`. */
export function typeText(schema: ApiSchema): string {
  if (schema.$ref) return nameOf(schema)!;
  if (schema.const !== undefined) return `"${schema.const}"`;
  if (schema.enum) return schema.enum.map((value) => `"${value}"`).join(" | ");
  if (schema.allOf) return schema.allOf.map(typeText).join(" and ");
  if (schema.anyOf) return schema.anyOf.map(typeText).join(" or ");
  if (schema.prefixItems) return `[${schema.prefixItems.map(typeText).join(", ")}]`;
  if (schema.items) return `${typeText(schema.items)}[]`;
  if (schema.additionalProperties) return `map of ${typeText(schema.additionalProperties)}`;
  if (Array.isArray(schema.type)) return schema.type.join(" or ");
  return schema.type === undefined ? "any" : schema.format ? `${schema.type} (${schema.format})` : schema.type;
}

/** The fields of a schema, those of what it is made of included. */
export function fieldsOf(schema: ApiSchema, api: ApiDescription): ApiField[] {
  const target = schema.$ref ? api.components.schemas[nameOf(schema)!] ?? {} : schema;
  const own = Object.entries(target.properties ?? {}).map(([name, field]) => ({
    name, type: typeText(field), required: target.required?.includes(name) ?? false, description: field.description,
  }));
  return [...own, ...(target.allOf ?? []).flatMap((part) => fieldsOf(part, api))];
}

/** The named schemas something is made of, itself first when it has a name, each once. */
export function namedIn(schema: ApiSchema, api: ApiDescription, found: string[] = []): string[] {
  const name = nameOf(schema);
  if (name) {
    if (found.includes(name)) return found;
    found.push(name);
    return namedIn(api.components.schemas[name] ?? {}, api, found);
  }
  const inside = [schema.items, schema.additionalProperties, ...(schema.prefixItems ?? []), ...(schema.allOf ?? []), ...(schema.anyOf ?? []), ...Object.values(schema.properties ?? {})];
  for (const part of inside) if (part) namedIn(part, api, found);
  return found;
}
