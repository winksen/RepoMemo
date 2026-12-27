import { CodeView } from "./CodeView";
import { SafeMarkdown } from "./SafeMarkdown";

type Text = string | string[];
interface Output { output_type?: string; text?: Text; data?: Record<string, Text>; ename?: string; evalue?: string }
interface Cell { cell_type?: string; source?: Text; outputs?: Output[] }

const join = (text: Text | undefined) => Array.isArray(text) ? text.join("") : text ?? "";

/** A notebook's cells with their code, text and saved outputs (V0.14.150). Nothing is run, and no saved HTML is shown.
 *  Null when the file is not a notebook. */
export function notebookView(source: string) {
  let notebook: { cells?: Cell[]; metadata?: { language_info?: { name?: string } } };
  try { notebook = JSON.parse(source); } catch { return null; }
  if (!Array.isArray(notebook.cells)) return null;
  const language = notebook.metadata?.language_info?.name ?? "python";
  return <div aria-label="Notebook" className="shared-notebook" role="group">
    {notebook.cells.map((cell, index) => <div key={index}>
      {cell.cell_type === "markdown"
        ? <div className="shared-markdown"><SafeMarkdown>{join(cell.source)}</SafeMarkdown></div>
        : <CodeView language={cell.cell_type === "code" ? language : null} linked={false} text={join(cell.source)} />}
      {cell.outputs?.map((output, position) => {
        const picture = output.data?.["image/png"];
        const text = output.output_type === "error" ? `${output.ename ?? "Error"}: ${output.evalue ?? ""}` : join(output.text ?? output.data?.["text/plain"]);
        return picture
          ? <img alt="Saved output" key={position} src={`data:image/png;base64,${join(picture).trim()}`} />
          : text ? <pre className="shared-content-preview" key={position}>{text}</pre> : null;
      })}
    </div>)}
  </div>;
}
