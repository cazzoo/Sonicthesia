// The browser's file chooser, drag and drop, and downloads. Used by dialog.rs.
//
// A file is given back as [name, bytes, ""], or [name, null, why] when it is not read:
// "large" (over the limit of its kind), "space" (no room to keep it) or "unreadable".

/** Bytes kept free for the saved game itself. */
const SPARE = 5e6;

/** Settles the chooser that is open, if any, as if nothing was chosen. */
let dismiss = null;

async function room() {
  try {
    const { usage, quota } = await navigator.storage.estimate();
    return quota ? quota - usage - SPARE : Infinity;
  } catch {
    return Infinity;
  }
}

async function read(files, limits) {
  const max = new Map(limits);
  let free = await room();
  const entries = [];
  for (const file of files) {
    const limit = max.get(file.name.split(".").pop().toLowerCase());
    let why = "";
    if (limit === undefined) why = "unreadable";
    else if (file.size > limit) why = "large";
    else if (file.size > free) why = "space";
    if (!why) {
      try {
        entries.push([file.name, new Uint8Array(await file.arrayBuffer()), ""]);
        free -= file.size;
        continue;
      } catch {
        why = "unreadable";
      }
    }
    entries.push([file.name, null, why]);
  }
  return entries;
}

/** A button on the page, for a browser that will not open the chooser from the game. */
function offer(input, cancel) {
  const box = document.createElement("div");
  box.className = "chooser";
  box.setAttribute("role", "dialog");
  box.setAttribute("aria-label", "Choose files");
  const panel = document.createElement("div");
  const button = (text, quiet, action) => {
    const b = document.createElement("button");
    b.type = "button";
    b.textContent = text;
    if (quiet) b.className = "quiet-button";
    b.onclick = action;
    panel.append(b);
    return b;
  };
  const open = button(input.multiple ? "Choose files" : "Choose a file", false, () => input.click());
  button("Cancel", true, cancel);
  box.append(panel);
  document.body.append(box);
  open.focus();
  return box;
}

export function choose_files(accept, multiple, limits) {
  dismiss?.();
  return new Promise((resolve) => {
    const input = document.createElement("input");
    input.type = "file";
    input.accept = accept;
    input.multiple = multiple;
    input.hidden = true;
    input.className = "chooser-input";
    let box = null;
    const close = () => {
      dismiss = null;
      box?.remove();
      input.remove();
      document.getElementById("game")?.focus();
    };
    const cancel = () => {
      close();
      resolve([]);
    };
    dismiss = cancel;
    input.addEventListener("cancel", cancel);
    input.addEventListener("change", () => {
      const files = [...input.files];
      close();
      resolve(read(files, limits));
    });
    document.body.append(input);
    try {
      // Throws when the click no longer counts; `click()` alone would say nothing.
      if (input.showPicker) input.showPicker();
      else if (navigator.userActivation?.isActive === false) throw new Error("no activation");
      else input.click();
    } catch {
      box = offer(input, cancel);
    }
  });
}

export function download(name, data) {
  const url = URL.createObjectURL(new Blob([data], { type: "application/octet-stream" }));
  const link = document.createElement("a");
  link.href = url;
  link.download = name;
  document.body.append(link);
  link.click();
  link.remove();
  // Some browsers read the link after the click has returned.
  setTimeout(() => URL.revokeObjectURL(url), 60_000);
}

let dropLimits = null;

export function set_drop_limits(limits) {
  dropLimits = limits;
}

/** Takes the files dropped anywhere on the page, so the browser never opens one. */
export function listen_for_drops(dropped) {
  const hasFiles = (event) => event.dataTransfer?.types.includes("Files");
  // Captured before the game's canvas, which stops the event there.
  window.addEventListener("dragover", (event) => {
    if (hasFiles(event)) event.preventDefault();
  }, true);
  window.addEventListener("drop", (event) => {
    if (!hasFiles(event)) return;
    event.preventDefault();
    const files = [...event.dataTransfer.files];
    if (dropLimits && files.length) read(files, dropLimits).then(dropped);
  }, true);
}
