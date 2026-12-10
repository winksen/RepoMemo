/** An embedding model is told apart by its name: no server says which of its models embed. */
const EMBEDS = /embed|(^|[-_/])(bge|e5|gte|minilm)([-_:.]|$)/i;

/** One text model and one embedding model out of what a server offers (V0.11.255). */
export function proposeModels(models: string[]): { text: string | null; embedding: string | null } {
  return {
    text: models.find((name) => !EMBEDS.test(name)) ?? null,
    embedding: models.find((name) => EMBEDS.test(name)) ?? null,
  };
}
