import { expect, it } from "vitest";
import type { KnowledgeEdge } from "../types";
import { arrangeClusters, topicsOf } from "../web/map/clusters";

const node = (id: string) => ({ id, radius: 8, title: `${id}.pdf` });
const edge = (source: string, target: string, reason: string) => ({ source, target, kind: "reference", weight: 1, reason }) as KnowledgeEdge;

it("groups linked files, names each group by what its links share, and leaves the others unplaced", () => {
  const { positions, clusters } = arrangeClusters(
    ["a", "b", "c", "d", "alone"].map(node),
    [edge("a", "b", "Both quote 7503012345"), edge("c", "d", "Both in the folder Visa")],
    900,
  );
  expect(clusters.map((cluster) => cluster.label).sort()).toEqual(["7503012345", "Visa"]);
  expect([...positions.keys()].sort()).toEqual(["a", "b", "c", "d"]);
});

it("lists the groups as topics, the largest first", () => {
  const topics = topicsOf(["a", "b", "c", "d", "e", "alone"].map(node), [edge("c", "d", "Both in the folder Visa"), edge("a", "b", "Both quote 75"), edge("b", "e", "Both quote 75")]);
  expect(topics).toEqual([{ label: "75", members: ["b", "a", "e"] }, { label: "Visa", members: ["c", "d"] }]);
});
