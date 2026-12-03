import { createServer } from "node:http";
import { readFileSync } from "node:fs";

const fixture = file => readFileSync(new URL(file, import.meta.url), "utf8");

async function listen(handler) {
  const requests = [];
  const server = createServer((request, response) => {
    requests.push(request.url);
    response.setHeader("Access-Control-Allow-Origin", "*");
    response.setHeader("Cache-Control", "no-store");
    if (handler) handler(request, response);
    else response.writeHead(200).end("component Unexpected");
  });
  await new Promise((accept, reject) => {
    server.once("error", reject);
    server.listen(0, "127.0.0.1", accept);
  });
  return {
    origin: `http://127.0.0.1:${server.address().port}`,
    requests,
    close() {
      server.close();
      server.closeAllConnections();
    },
  };
}

export const paint = "#1b8a91";
export const childStart = Buffer.byteLength("\uFEFF---\nname: Child\n---\n' Café\n");
export const childEnd = childStart + Buffer.byteLength("component Child");

export function assertDirectiveRange(assert, diagnostic, text, directive, sourceId) {
  const offset = text.indexOf(directive);
  assert(offset >= 0);
  assert.equal(diagnostic.source?.source_id, sourceId);
  assert.equal(diagnostic.source.start, Buffer.byteLength(text.slice(0, offset)));
  assert.equal(diagnostic.source.end, Buffer.byteLength(text.slice(0, offset) + directive));
}

export async function openOrigins() {
  const denied = await listen();
  const routes = new Map([
    ["/dir/outer.iuml", fixture("./outer.iuml")],
    ["/dir/nested/child.iuml?from=https://unused.invalid", fixture("./child.iuml")],
    ["/themes/puml-theme-lagoon.puml", fixture("./puml-theme-lagoon.puml")],
    ["/themes/accents.iuml", fixture("./accents.iuml")],
    ["/themes/puml-theme-direct.puml", fixture("./accents.iuml")],
    ["/selected.puml", fixture("./selected.puml")],
    ["/unclosed.puml", "@startuml\ncomponent AtEof\n"],
    ["/repeat.iuml", "Existing --> Child : repeated\n"],
    ["/relative-denied.iuml", `!include ${denied.origin}/nested\n`],
    ["/dir/missing-child.iuml", "!include missing.iuml\n"],
    ["/dir/big-child.iuml", "!include big.iuml\n"],
    ["/dir/cycle.iuml", "!include ./nested/../cycle.iuml\n"],
    ["/dir//item", "component Outer\n!include ../item\n"],
    ["/dir/item", "component Inner\n"],
  ]);
  let allowed;
  try {
    allowed = await listen((request, response) => {
      switch (request.url) {
        case "/empty-on-first-read.iuml":
          return response.end(allowed.requests.filter(path => path === request.url).length === 1
            ? "' Empty snapshot\n" : "component Changed");
        case "/retained.puml?one":
        case "/retained.puml?two":
        case "/retained.puml?three":
        case "/retained.puml?four":
          return response.end("@startuml\n' Empty first body\n@enduml\n".padEnd(2 * 1024 * 1024, " "));
        case "/moved":
          return response.writeHead(302, { Location: "./dir/outer.iuml" }).end();
        case "/redirect-denied":
        case "/redirect-cross-origin":
          return response.writeHead(302, { Location: `${denied.origin}/redirected` }).end();
        case "/redirect-loop":
          return response.writeHead(302, { Location: "./redirect-loop" }).end();
        case "/dir/big.iuml": {
          // No declared Content-Length. Exercise the stream limit.
          const chunk = " ".repeat(1024 * 1024);
          for (let index = 0; index < 8; index++) response.write(chunk);
          return response.end("component TooBig");
        }
        default: {
          const content = routes.get(request.url);
          return content === undefined ? response.writeHead(404).end() : response.end(content);
        }
      }
    });
  } catch (error) {
    denied.close();
    throw error;
  }
  return {
    allowed, denied,
    close() { allowed.close(); denied.close(); },
  };
}

export function diagram(directives, sibling = false) {
  return `@startuml\n${directives}\ncomponent Existing\n@enduml\n${sibling ? "@startuml\ncomponent Sibling\n@enduml\n" : ""}`;
}

export function direct(allowed) {
  return `@startuml\n!includeurl ${allowed}/selected.puml!second\n!theme direct from ${allowed}/themes\ncomponent Existing\nExisting --> Child\n@enduml\n`;
}
