// Local document readers. Files stay in the browser.

export function markdownToText(source) {
  return source
    .replace(/^#{1,6}\s+/gm, "")
    .replace(/[*_`]+/g, "")
    .replace(/\[([^\]]+)\]\([^)]+\)/g, "$1")
    .replace(/\n{3,}/g, "\n\n")
    .trim();
}

export function htmlToText(source) {
  return source
    .replace(/<script[\s\S]*?<\/script>/gi, " ")
    .replace(/<style[\s\S]*?<\/style>/gi, " ")
    .replace(/<[^>]+>/g, " ")
    .replace(/&nbsp;/g, " ")
    .replace(/&amp;/g, "&")
    .replace(/&lt;/g, "<")
    .replace(/&gt;/g, ">")
    .replace(/&#(\d+);/g, (_, n) => String.fromCharCode(Number(n)))
    .replace(/\s+/g, " ")
    .trim();
}

function u16(view, at) {
  return view.getUint16(at, true);
}
function u32(view, at) {
  return view.getUint32(at, true);
}

async function inflate(bytes) {
  if (typeof DecompressionStream !== "function") {
    throw new Error("This browser cannot unpack EPUB files.");
  }
  const stream = new Blob([bytes]).stream().pipeThrough(new DecompressionStream("deflate-raw"));
  return new Uint8Array(await new Response(stream).arrayBuffer());
}

async function unzip(buffer) {
  const view = new DataView(buffer);
  const bytes = new Uint8Array(buffer);
  const files = new Map();
  let at = 0;
  while (at + 30 <= bytes.length) {
    if (u32(view, at) !== 0x04034b50) break;
    const method = u16(view, at + 8);
    const compressed = u32(view, at + 18);
    const nameLen = u16(view, at + 26);
    const extraLen = u16(view, at + 28);
    const name = new TextDecoder().decode(bytes.subarray(at + 30, at + 30 + nameLen));
    const start = at + 30 + nameLen + extraLen;
    const payload = bytes.subarray(start, start + compressed);
    let data = payload;
    if (method === 8) data = await inflate(payload);
    else if (method !== 0) throw new Error(`Unsupported EPUB compression (${method}).`);
    files.set(name, data);
    at = start + compressed;
  }
  return files;
}

function xmlText(bytes) {
  return new TextDecoder().decode(bytes);
}

function resolvePath(base, href) {
  if (!base) return href;
  const parts = base.split("/").slice(0, -1).concat(href.split("/"));
  const out = [];
  for (const part of parts) {
    if (!part || part === ".") continue;
    if (part === "..") out.pop();
    else out.push(part);
  }
  return out.join("/");
}

export async function epubToText(buffer) {
  const files = await unzip(buffer);
  const container = files.get("META-INF/container.xml");
  if (!container) throw new Error("EPUB has no container.xml.");
  const root = xmlText(container).match(/full-path="([^"]+)"/)?.[1];
  if (!root || !files.has(root)) throw new Error("EPUB package file is missing.");
  const opf = xmlText(files.get(root));
  const manifest = new Map();
  for (const match of opf.matchAll(/<item\b[^>]*>/gi)) {
    const tag = match[0];
    const id = tag.match(/\bid="([^"]+)"/)?.[1];
    const href = tag.match(/\bhref="([^"]+)"/)?.[1];
    if (id && href) manifest.set(id, resolvePath(root, href));
  }
  const spine = [...opf.matchAll(/<itemref\b[^>]*\bidref="([^"]+)"/gi)].map((match) => match[1]);
  const chapters = [];
  for (const id of spine) {
    const path = manifest.get(id);
    const data = path && files.get(path);
    if (!data) continue;
    const text = htmlToText(xmlText(data));
    if (text) chapters.push(text);
  }
  if (!chapters.length) throw new Error("EPUB has no readable chapters.");
  return chapters.join("\n\n");
}

export async function readDocument(file) {
  const name = file.name.toLowerCase();
  if (name.endsWith(".epub")) return epubToText(await file.arrayBuffer());
  const text = await file.text();
  if (name.endsWith(".md") || name.endsWith(".markdown")) return markdownToText(text);
  return text;
}

export function splitChapters(text) {
  const chapters = [];
  let title = "Chapter 1";
  let body = [];
  let numbered = 1;
  const push = () => {
    const joined = body.join("\n").trim();
    if (joined) chapters.push({ title, text: joined });
    body = [];
  };
  for (const line of text.split(/\n/)) {
    const trimmed = line.trim();
    if (trimmed === "---") {
      push();
      numbered += 1;
      title = `Chapter ${numbered}`;
      continue;
    }
    const heading = /^(#{1,6})\s+(.+)$/.exec(trimmed);
    if (heading) {
      if (body.some((row) => row.trim()) || chapters.length) push();
      title = heading[2].trim();
      continue;
    }
    body.push(line);
  }
  push();
  return chapters.length ? chapters : [{ title: "Chapter 1", text: text.trim() }];
}
