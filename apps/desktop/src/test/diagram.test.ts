import { describe, expect, it } from "vitest";
import { drawioDiagram, mermaidDiagram } from "../lib/diagram";

describe("diagrams", () => {
  it("lays a flowchart out in ranks", () => {
    const found = mermaidDiagram("graph TD\n A[Start] -->|go| B{Choose}\n B --> A")!;
    expect(found.nodes.map((node) => node.label)).toEqual(["Start", "Choose"]);
    expect(found.edges[0]).toEqual({ from: "A", to: "B", label: "go" });
    expect(mermaidDiagram("sequenceDiagram\n A->>B: hi")).toBeNull();
  });

  it("keeps only the text of a hostile label", () => {
    const xml = `<mxGraphModel><root><mxCell id="a" vertex="1" value="&lt;img src=x onerror=alert(1)&gt;Box"><mxGeometry x="1" y="2" width="10" height="10"/></mxCell></root></mxGraphModel>`;
    expect(drawioDiagram(xml)!.nodes[0].label).toBe("Box");
  });
});
