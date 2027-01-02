// The storage of a site in a browser, for the tests of `js/opfs.js`: Node.js
// has none.
//
// It does what Firefox and Chrome were seen to do when the storing of a
// dictionary is cut off (lindera/lindera#1777). A new file is empty, and its
// content gets there at once with `close()`. A directory cannot be removed
// while one of its files is written, and a file that was removed cannot be
// read. A tab that is closed stops, and its locks and writers go.

const tick = () => new Promise((resolve) => setImmediate(resolve));

class File {
  content = new Uint8Array(0);
  writers = 0;
  removed = false;
  error = undefined;

  async getFile() {
    if (this.error) throw this.error;
    const { content } = this;
    return {
      size: content.length,
      arrayBuffer: async () => {
        await tick();
        if (this.removed) throw new DOMException("removed", "NotFoundError");
        return content.slice().buffer;
      },
    };
  }

  remove() {
    this.removed = true;
  }
}

class Directory {
  kind = "directory";
  children = new Map();

  constructor(site) {
    this.site = site;
  }

  #get(name, make, options) {
    if (!this.children.has(name)) {
      if (!options?.create) throw new DOMException(name, "NotFoundError");
      this.children.set(name, make());
    }
    return this.children.get(name);
  }

  async getDirectoryHandle(name, options) {
    return this.#get(name, () => new Directory(this.site), options);
  }

  async getFileHandle(name, options) {
    const file = this.#get(name, () => new File(), options);
    return {
      getFile: () => file.getFile(),
      createWritable: () => this.site.write(file),
    };
  }

  async removeEntry(name) {
    const child = this.#get(name);
    await tick();
    if (child.writers > 0) {
      throw new DOMException(name, "NoModificationAllowedError");
    }
    child.remove();
    this.children.delete(name);
  }

  async *entries() {
    yield* [...this.children];
  }

  get writers() {
    return [...this.children.values()].reduce((n, c) => n + c.writers, 0);
  }

  set writers(n) {
    for (const child of this.children.values()) child.writers = n;
  }

  remove() {
    for (const child of this.children.values()) child.remove();
  }
}

// `navigator.locks`, for one tab or more: in the order of the requests, and
// the shared ones at the same time.
class Locks {
  #requests = [];

  request(name, { mode }, callback) {
    return new Promise((resolve, reject) => {
      const run = async () => callback();
      const settle = () => run().then(resolve, reject);
      this.#requests.push({ name, mode, settle, held: false });
      this.#grant();
    });
  }

  #grant() {
    for (const [i, request] of this.#requests.entries()) {
      const free = this.#requests
        .slice(0, i)
        .filter(({ name }) => name === request.name)
        .every(({ mode }) => mode === "shared" && request.mode === "shared");
      if (!free || request.held) continue;
      request.held = true;
      request.settle().then(() => {
        this.#requests.splice(this.#requests.indexOf(request), 1);
        this.#grant();
      });
    }
  }
}

export class Site {
  #root = new Directory(this);
  #writes = 0;
  #cut;

  constructor() {
    this.navigator = {
      storage: { getDirectory: async () => this.#root },
      locks: new Locks(),
    };
  }

  // The next writing but `n - 1` fails, as when the storage is full.
  fillAt(n) {
    this.#writes = 0;
    this.#cut = { n };
  }

  // The next writing but `n - 1` stops when it gets to `reached`, until
  // `resume()` is called.
  stopAt(n) {
    const stop = { n };
    stop.reached = new Promise((resolve) => (stop.reach = resolve));
    stop.resumed = new Promise((resolve) => (stop.resume = resolve));
    this.#writes = 0;
    this.#cut = stop;
    return stop;
  }

  // The tab that stopped is closed, and the site is opened again.
  reopen() {
    this.#cut = undefined;
    this.#root.writers = 0;
    this.navigator.locks = new Locks();
  }

  async write(file) {
    file.writers++;
    const cut = ++this.#writes === this.#cut?.n ? this.#cut : undefined;
    let content;
    return {
      write: async (data) => {
        await tick();
        if (cut?.reached) {
          cut.reach();
          await cut.resumed;
        } else if (cut) {
          file.writers--;
          throw new DOMException("full", "QuotaExceededError");
        }
        content = data.slice();
      },
      close: async () => {
        await tick();
        file.content = content;
        file.writers--;
      },
    };
  }

  // The directory of the dictionaries.
  async dictionaries() {
    const lindera = await this.#root.getDirectoryHandle("lindera", {
      create: true,
    });
    return lindera.getDirectoryHandle("dictionaries", { create: true });
  }

  // Puts the files of a dictionary there, without the functions of `opfs.js`.
  async put(name, files) {
    const dictionaries = await this.dictionaries();
    const directory = await dictionaries.getDirectoryHandle(name, {
      create: true,
    });
    for (const [fileName, content] of Object.entries(files)) {
      const file = await directory.getFileHandle(fileName, { create: true });
      const writable = await file.createWritable();
      await writable.write(content);
      await writable.close();
    }
  }
}

// A zip archive of the files, which it stores as they are.
export function zip(files) {
  const parts = [];
  const central = [];
  let offset = 0;
  const record = (size, fields) => {
    const view = new DataView(new ArrayBuffer(size));
    for (const [at, value, bytes = 4] of fields) {
      if (bytes === 2) view.setUint16(at, value, true);
      else view.setUint32(at, value, true);
    }
    return new Uint8Array(view.buffer);
  };
  for (const [name, content] of Object.entries(files)) {
    const path = new TextEncoder().encode(name);
    const local = record(30, [
      [0, 0x04034b50],
      [18, content.length],
      [22, content.length],
      [26, path.length, 2],
    ]);
    central.push(
      record(46, [
        [0, 0x02014b50],
        [20, content.length],
        [24, content.length],
        [28, path.length, 2],
        [42, offset],
      ]),
      path,
    );
    parts.push(local, path, content);
    offset += local.length + path.length + content.length;
  }
  const end = record(22, [
    [0, 0x06054b50],
    [10, central.length / 2, 2],
    [16, offset],
  ]);
  return new Blob([...parts, ...central, end]);
}
