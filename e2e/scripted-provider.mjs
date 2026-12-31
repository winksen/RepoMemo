// A model for the browser journeys (V0.11.65): an OpenAI-compatible endpoint whose replies are fixed, so that Ask and CAIRN
// can be walked without a real provider. It decides from the request only.
import { createServer } from "node:http";

const ANSWER = "A booking that is not confirmed within 24 hours is released [1].";
const TASK_TITLE = "Walk the marina";

function reply(messages) {
  const system = messages.filter((message) => message.role === "system").map((message) => String(message.content)).join("\n");
  // The brief a workspace needs before CAIRN answers in it (V0.9.157): the two sections it cannot be without.
  if (system.includes("You write the brief of a workspace")) return JSON.stringify({ purpose: { text: "The rules of a marina's bookings." }, structure: { text: "One note with its decisions." } });
  // Ask and the summaries take plain text.
  if (!system.includes("exactly one JSON object")) return ANSWER;
  // CAIRN's loop on the JSON protocol: a task request is proposed once, everything else is answered at once.
  const asked = messages.filter((message) => message.role === "user").map((message) => String(message.content)).join("\n");
  const proposed = messages.some((message) => message.role === "assistant" && String(message.content).includes("propose_task"));
  // Ask, picked from the menu or the evidence page: its tool first, then an answer that cites the passage the tool names.
  const said = messages.filter((message) => message.role === "assistant").map((message) => String(message.content)).join("\n");
  if (system.includes("Call the tool ask_question first") && !said.includes("ask_question")) return JSON.stringify({ tool: "ask_question", arguments: { subject: asked } });
  const handle = asked.match(/\[E\d+\]/)?.[0];
  if (/create a task/i.test(asked) && !proposed) return JSON.stringify({ tool: "propose_task", arguments: { title: TASK_TITLE } });
  return JSON.stringify({ answer: proposed ? "I have proposed the task. Confirm it to make it." : `Unconfirmed bookings are released after 24 hours${handle ? ` ${handle}` : ""}.` });
}

createServer((request, response) => {
  const send = (status, body) => {
    response.writeHead(status, { "content-type": "application/json" });
    response.end(JSON.stringify(body));
  };
  if (request.method === "GET" && request.url.endsWith("/models")) return send(200, { data: [{ id: "scripted" }] });
  if (request.method !== "POST" || !request.url.endsWith("/chat/completions")) return send(404, { error: { message: "not offered" } });
  let raw = "";
  request.on("data", (chunk) => (raw += chunk));
  request.on("end", () => {
    const { messages = [] } = JSON.parse(raw || "{}");
    send(200, { choices: [{ message: { role: "assistant", content: reply(messages) } }], usage: { prompt_tokens: 10, completion_tokens: 10 } });
  });
}).listen(8080, "0.0.0.0");
