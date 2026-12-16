// A mail catcher for the API checks (V0.11.442): the smallest SMTP server RepoMemo will send to. It greets, offers
// STARTTLS (the server never sends in plain text), takes any sender and recipient without a password and keeps each
// message, its base64 body decoded. Not a mail server: one connection at a time is enough for the checks.
import net from "node:net";
import tls from "node:tls";

/** Starts listening; returns the messages caught so far (`{ to, subject, text }`) and a way to stop. */
export function startCatcher({ port, key, cert }) {
  const messages = [];
  const context = tls.createSecureContext({ key, cert });
  const server = net.createServer((plain) => {
    let socket = plain;
    let buffer = "";
    let data = null;
    let to = [];
    const say = (line) => socket.write(line + "\r\n");
    const onData = (chunk) => {
      buffer += chunk.toString("latin1");
      for (;;) {
        if (data !== null) {
          const end = buffer.indexOf("\r\n.\r\n");
          if (end < 0) return;
          messages.push(parse(data + buffer.slice(0, end), to));
          buffer = buffer.slice(end + 5);
          data = null; to = [];
          say("250 Kept");
          continue;
        }
        const end = buffer.indexOf("\r\n");
        if (end < 0) return;
        const line = buffer.slice(0, end);
        buffer = buffer.slice(end + 2);
        const verb = line.slice(0, 4).toUpperCase();
        if (verb === "EHLO") { socket.write("250-catcher\r\n" + (socket === plain ? "250-STARTTLS\r\n" : "") + "250 8BITMIME\r\n"); }
        else if (verb === "HELO") say("250 catcher");
        else if (line.toUpperCase() === "STARTTLS") {
          say("220 Go ahead");
          plain.removeListener("data", onData);
          socket = new tls.TLSSocket(plain, { isServer: true, secureContext: context });
          socket.on("data", onData);
          socket.on("error", () => {});
          buffer = "";
        } else if (verb === "MAIL") say("250 OK");
        else if (verb === "RCPT") { to.push(line.replace(/^.*<([^>]*)>.*$/, "$1").toLowerCase()); say("250 OK"); }
        else if (verb === "DATA") { data = ""; say("354 End with a dot"); }
        else if (verb === "QUIT") { say("221 Bye"); socket.end(); }
        else if (verb === "RSET" || verb === "NOOP") say("250 OK");
        else say("502 Not here");
      }
    };
    plain.on("data", onData);
    plain.on("error", () => {});
    say("220 catcher ESMTP");
  });
  server.listen(port);
  return { messages, close: () => server.close() };
}

function parse(raw, to) {
  const split = raw.indexOf("\r\n\r\n");
  const head = raw.slice(0, split).replace(/\r\n[ \t]+/g, " ");
  let body = raw.slice(split + 4).replace(/^\.\./gm, ".");
  if (/^content-transfer-encoding:\s*base64/im.test(head)) body = Buffer.from(body.replace(/\s+/g, ""), "base64").toString("utf8");
  const subject = (/^subject:\s*(.*)$/im.exec(head)?.[1] ?? "").replace(/=\?utf-8\?b\?([^?]*)\?=\s*/gi, (_, part) => Buffer.from(part, "base64").toString("utf8"));
  return { to, subject, text: body };
}
