/** ZIP archives, unpacked in the browser so that each file goes through the same limits as one that is chosen (V0.14.57). */

/** A file inside an archive: what the upload filter needs to know of it before it is unpacked. */
export interface ZipEntry {
  name: string;
  size: number;
  /** Its folder path, below a folder named after the archive. */
  webkitRelativePath: string;
  open: () => Promise<File>;
}

const MAX_ENTRIES = 5000;
/** All of it is held in memory until it is sent. */
const MAX_BYTES = 500 * 1024 * 1024;

/** The files an archive lists, not unpacked yet. Throws a sentence for the person when it cannot be read. */
export async function zipEntries(archive: File): Promise<ZipEntry[]> {
  // The list of the files is at the end, before a comment of 64 KB at most.
  const tail = new DataView(await archive.slice(Math.max(0, archive.size - 65_557)).arrayBuffer());
  let end = tail.byteLength - 22;
  while (end >= 0 && tail.getUint32(end, true) !== 0x06054b50) end -= 1;
  if (end < 0) throw new Error(`${archive.name} is not a ZIP archive, or it is damaged.`);
  const [count, length, start] = [tail.getUint16(end + 10, true), tail.getUint32(end + 12, true), tail.getUint32(end + 16, true)];
  if (count > MAX_ENTRIES || start === 0xffffffff) throw new Error(`${archive.name} holds more than ${MAX_ENTRIES} files. Unpack it first, then choose the folder.`);
  const list = new DataView(await archive.slice(start, start + length).arrayBuffer());
  const root = archive.name.replace(/\.zip$/i, "");
  const entries: ZipEntry[] = [];
  for (let at = 0; at + 46 <= list.byteLength && list.getUint32(at, true) === 0x02014b50;) {
    const [nameLength, extraLength, commentLength] = [28, 30, 32].map((offset) => list.getUint16(at + offset, true));
    const encrypted = (list.getUint16(at + 8, true) & 1) === 1;
    const method = list.getUint16(at + 10, true);
    const [packed, size, offset] = [20, 24, 42].map((field) => list.getUint32(at + field, true));
    const path = nameOf(new Uint8Array(list.buffer, at + 46, Math.min(nameLength, list.byteLength - at - 46)));
    at += 46 + nameLength + extraLength + commentLength;
    // The names come from the archive: no way out of its folder.
    const parts = path.replace(/\\/g, "/").split("/").filter((part) => part && part !== "." && part !== "..");
    const name = parts[parts.length - 1];
    if (!name || path.endsWith("/") || parts[0] === "__MACOSX") continue;
    if (encrypted) throw new Error(`${archive.name} opens only with a password. Unpack it first, then choose the folder.`);
    const webkitRelativePath = [...(parts.length > 1 && parts[0] === root ? [] : [root]), ...parts].join("/");
    const open = async () => {
      const file = new File([await unpack(archive, { method, packed, size, offset, name })], name);
      Object.defineProperty(file, "webkitRelativePath", { value: webkitRelativePath });
      return file;
    };
    entries.push({ name, size, webkitRelativePath, open });
  }
  if (entries.reduce((sum, entry) => sum + entry.size, 0) > MAX_BYTES) throw new Error(`${archive.name} holds more than 500 MB. Unpack it first, then choose the folder.`);
  return entries;
}

function nameOf(bytes: Uint8Array): string {
  try { return new TextDecoder("utf-8", { fatal: true }).decode(bytes); } catch { return new TextDecoder("windows-1252").decode(bytes); }
}

async function unpack(archive: File, entry: { method: number; packed: number; size: number; offset: number; name: string }): Promise<Blob> {
  const damaged = new Error(`${entry.name} could not be unpacked: the archive is damaged.`);
  const head = new DataView(await archive.slice(entry.offset, entry.offset + 30).arrayBuffer());
  if (head.byteLength < 30 || head.getUint32(0, true) !== 0x04034b50) throw damaged;
  const start = entry.offset + 30 + head.getUint16(26, true) + head.getUint16(28, true);
  const data = archive.slice(start, start + entry.packed);
  if (entry.method === 0) return data;
  if (entry.method !== 8) throw new Error(`${entry.name} is packed in a way this browser cannot read. Unpack the archive first, then choose the folder.`);
  const reader = data.stream().pipeThrough(new DecompressionStream("deflate-raw")).getReader();
  const parts: BlobPart[] = [];
  let size = 0;
  try {
    for (let part = await reader.read(); !part.done; part = await reader.read()) {
      size += part.value.byteLength;
      // More than it says of itself: the size it was accepted for does not hold.
      if (size > entry.size) { await reader.cancel(); throw damaged; }
      parts.push(part.value);
    }
  } catch { throw damaged; }
  return new Blob(parts);
}
