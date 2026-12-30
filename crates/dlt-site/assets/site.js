// On a small screen, open the same navigation from the top bar. Without popovers
// or without this script it stays below the article, with every link accessible.
(() => {
  const menu = document.querySelector(".site-menu");
  const nav = document.getElementById("site-nav");
  if (!menu || !nav) return;
  for (const link of nav.querySelectorAll("a")) {
    if (link.pathname === location.pathname) link.setAttribute("aria-current", "page");
  }
  if (!("popoverTargetElement" in menu)) return;

  const narrow = matchMedia("(max-width: 56rem)");
  const layout = () => {
    menu.hidden = !narrow.matches;
    if (narrow.matches) nav.setAttribute("popover", "auto");
    else nav.removeAttribute("popover");
  };
  layout();
  narrow.addEventListener("change", layout);
  // Escape and outside clicks are native. Tab and the search shortcut can also leave the menu.
  document.addEventListener("focusin", (event) => {
    if (nav.matches(":popover-open") && event.target !== menu && !nav.contains(event.target)) nav.hidePopover();
  });
})();

// Cards: a preview for every link to a page and for every symbol in a formula. Each card is
// a small file. The cards of what is on the screen or near it are fetched ahead of time, so
// that a card is there as soon as the pointer is on its link.
const cards = (() => {
  const prefix = document.body.dataset.prefix || "";
  const cache = new Map();

  // The address of the card for an element, or null if it has none.
  const addressOf = (el) => {
    if (el.dataset.sym !== undefined) return "cards/s/" + el.dataset.sym + ".html";
    const href = el.getAttribute("href") || "";
    const wanted = href.match(/(?:^|\/)wanted\/#(.+)$/);
    if (wanted) return "cards/w/" + wanted[1] + ".html";
    const note = href.match(/(?:^|\/)wiki\/([^\/#]+)\/(?:#.*)?$/);
    if (note && el.pathname !== window.location.pathname) return "cards/n/" + note[1] + ".html";
    return null;
  };

  // A card that did not arrive is forgotten, so that it is asked for again the next time.
  const load = (address) => {
    if (!cache.has(address)) {
      const asked = fetch(prefix + address)
        .then((response) => (response.ok ? response.text() : ""))
        .catch(() => "");
      cache.set(address, asked);
      asked.then((html) => {
        if (!html && cache.get(address) === asked) cache.delete(address);
      });
    }
    return cache.get(address);
  };

  // Puts a card into an element. Cards are written with links from the site root.
  const fill = (box, html) => {
    box.innerHTML = html;
    box.querySelectorAll("a[href]").forEach((a) => {
      const href = a.getAttribute("href");
      if (!/^([a-z]+:|#|\/)/i.test(href)) a.setAttribute("href", prefix + href);
    });
  };
  return { addressOf, load, fill };
})();

(() => {
  const pop = document.createElement("div");
  pop.className = "card-pop";
  pop.id = "card-pop";
  pop.setAttribute("role", "tooltip");
  pop.hidden = true;
  document.body.append(pop);

  let anchor = null; // the element whose card is shown, or is being fetched to be shown
  let closed = null; // the element whose card the reader closed while pointing at it
  let focused = null; // the link whose card is shown because the link has the focus
  let hideTimer = 0;

  // What has a card: a symbol, and a link to a page of the wiki, wherever the link stands.
  const SOURCES = "[data-sym], a[href]";
  const target = (node) => {
    if (!(node instanceof Element) || node.closest(".card-pop, .sidebar[popover]")) return null;
    const el = node.closest(SOURCES);
    // The page that is selected in the graph has its card in the panel beside the graph.
    if (!el || (el.classList.contains("found") && el.closest(".gx-frame"))) return null;
    return cards.addressOf(el) ? el : null;
  };

  // Fetching ahead: whatever has a card and comes within a screen of the window. The graph
  // of all pages has every page in view at once, so there a card is fetched when it is
  // pointed at. A reader who has asked to save data gets no card that was not asked for.
  if (window.IntersectionObserver && !(navigator.connection && navigator.connection.saveData)) {
    const ahead = new IntersectionObserver(
      (entries) =>
        entries.forEach((entry) => {
          if (!entry.isIntersecting) return;
          ahead.unobserve(entry.target);
          cards.load(cards.addressOf(entry.target));
        }),
      { rootMargin: "100% 0px" },
    );
    document.querySelectorAll(SOURCES).forEach((el) => {
      if (!el.closest(".gx-frame") && cards.addressOf(el)) ahead.observe(el);
    });
  }

  const place = (el, x) => {
    // A link that wraps has one box per line; take the one under the pointer.
    const boxes = [...el.getClientRects()];
    const box = boxes.find((b) => x >= b.left && x <= b.right) || boxes[0] || el.getBoundingClientRect();
    const margin = 8;
    const width = pop.offsetWidth;
    const height = pop.offsetHeight;
    const side = el.closest("nav.sidebar");
    let left = (x ?? box.left) - 24;
    let top = box.bottom + 6;
    if (side && side.getBoundingClientRect().right + width + margin < window.innerWidth) {
      // A link of the sidebar has its card beside the sidebar, and the links under it stay free.
      left = side.getBoundingClientRect().right;
      top = Math.max(margin, Math.min(box.top - 12, window.innerHeight - height - margin));
    } else if (top + height > window.innerHeight - margin) {
      // Under the link, or over it if there is more room.
      const above = box.top - 6 - height;
      if (above > margin || box.top > window.innerHeight - box.bottom) top = Math.max(margin, above);
    }
    left = Math.max(margin, Math.min(left, window.innerWidth - width - margin));
    pop.style.left = left + window.scrollX + "px";
    pop.style.top = top + window.scrollY + "px";
  };

  const stay = () => {
    clearTimeout(hideTimer);
    hideTimer = 0;
  };

  const hide = () => {
    stay();
    if (anchor) anchor.removeAttribute("aria-describedby");
    anchor = null;
    focused = null;
    pop.hidden = true;
  };

  // The pointer is on nothing that has a card. A card that is shown stays for a moment, so
  // that the pointer can cross over to it. There is only ever one such wait, and it ends when
  // the pointer reaches a link or the card.
  const leave = (ms) => {
    if (!hideTimer && (anchor || !pop.hidden)) hideTimer = setTimeout(hide, ms);
  };

  const show = (el, x) => {
    stay();
    if (anchor && anchor !== el) anchor.removeAttribute("aria-describedby");
    anchor = el;
    const address = cards.addressOf(el);
    cards
      .load(address)
      // A card that did not arrive is asked for once more.
      .then((html) => html || cards.load(address))
      .then((html) => {
        if (anchor !== el) return;
        if (!html) return hide();
        cards.fill(pop, html);
        // The browser's own tooltip would cover the card.
        if (el.title) {
          el.dataset.title = el.title;
          el.removeAttribute("title");
        }
        pop.hidden = false;
        pop.scrollTop = 0;
        place(el, x);
        el.setAttribute("aria-describedby", pop.id);
      });
  };

  // The pointer has come onto something, or has moved on it. Whatever it is on decides what
  // is shown: the card of that link or symbol, the card that is open (the pointer is on it),
  // or nothing. A move counts like an arrival, so that a link which lost its card while the
  // pointer stayed on it gets it back as soon as the pointer moves.
  const point = (event) => {
    if (pop.contains(event.target)) return stay();
    // While a button is down the reader is dragging or selecting, not asking.
    const el = event.buttons ? null : target(event.target);
    if (el !== closed) closed = null;
    if (!el) return leave(220);
    stay();
    if (el === anchor || el === closed) return;
    // A card appears at once, in the graph of all pages too.
    show(el, event.clientX);
  };
  document.addEventListener("mouseover", point);
  document.addEventListener("mousemove", point);
  // The pointer has left the window.
  document.addEventListener("mouseout", (event) => {
    if (!event.relatedTarget) leave(220);
  });
  // Keyboard: a link shows its card while it has the focus. A link that was clicked has the
  // focus too, and is being followed, not asked about.
  document.addEventListener("focusin", (event) => {
    const el = target(event.target);
    if (!el || !el.matches(":focus-visible")) return;
    show(el);
    focused = el;
  });
  document.addEventListener("focusout", (event) => {
    if (focused && focused === anchor && !pop.contains(event.relatedTarget)) leave(150);
    focused = null;
  });
  // Escape closes the card, and it stays closed until the pointer has been somewhere else.
  document.addEventListener("keydown", (event) => {
    if (event.key !== "Escape") return;
    closed = anchor;
    hide();
  });
  // A page of the graph that is pressed is about to be dragged or selected.
  document.addEventListener("pointerdown", (event) => {
    if (event.target instanceof Element && event.target.closest(".gx-frame")) hide();
  });
  // Touch: a symbol is not a link, so a tap can show its card. A tap elsewhere closes it.
  document.addEventListener("click", (event) => {
    if (pop.contains(event.target)) return;
    const el = target(event.target);
    if (el && el.dataset.sym !== undefined) show(el, event.clientX);
    else hide();
  });
  window.addEventListener("resize", hide);
})();

// Let the arrow keys scroll a wide formula, example or table. A block that fits
// takes no extra turn in the tab order. Recheck when a closed section opens, the
// text column changes width or the maths fonts arrive.
(() => {
  const boxes = new Set(document.querySelectorAll(
    "main .katex-display, .body pre, .bibtex pre, .body table, .table-wrap, .known-table, .known-matrix, .setting-table",
  ));
  for (const math of document.querySelectorAll(".body p > .katex, .body li > .katex")) {
    boxes.add(math.parentElement);
  }
  if (!boxes.size) return;

  const focusable = (el, wide) => {
    if (wide) el.tabIndex = 0;
    else el.removeAttribute("tabindex");
  };
  const fit = (box) => {
    if (!box.matches("p, li")) return focusable(box, box.scrollWidth > box.clientWidth);
    // A single inline expression can be wider than its paragraph. Only that
    // expression should scroll, leaving the surrounding text in place.
    for (const math of box.querySelectorAll(":scope > .katex")) {
      const width = math.classList.contains("wide-math") ? math.scrollWidth : math.offsetWidth;
      const wide = width > box.clientWidth;
      math.classList.toggle("wide-math", wide);
      focusable(math, wide);
    }
  };
  const all = () => boxes.forEach(fit);
  if (window.ResizeObserver) {
    const observer = new ResizeObserver((entries) => entries.forEach((entry) => fit(entry.target)));
    boxes.forEach((box) => observer.observe(box));
  } else {
    all();
    window.addEventListener("resize", all);
  }
  if (document.fonts) document.fonts.ready.then(all);
})();

// Bibliography: search, year, topic and order, applied to the list that is already on the page.
(() => {
  const form = document.getElementById("bib-filter");
  const list = document.getElementById("bib-list");
  if (!form || !list) return;
  const count = document.getElementById("bib-count");
  const empty = document.getElementById("bib-empty");
  const entries = Array.from(list.children);
  const names = ["q", "year", "topic", "order"];
  const fold = (text) =>
    text
      .toLowerCase()
      .normalize("NFD")
      .replace(/[̀-ͯ]/g, "");
  // What a search looks through: the words that an entry shows, and what it keeps for the
  // search alone (the authors it does not name, and words with accents without them).
  const texts = new Map();
  const textOf = (entry) => {
    let text = texts.get(entry);
    if (text === undefined) {
      text = fold(entry.textContent) + " " + (entry.dataset.more || "");
      texts.set(entry, text);
    }
    return text;
  };
  const byAuthor = (a, b) => a.dataset.author.localeCompare(b.dataset.author);
  const orders = {
    newest: (a, b) => b.dataset.year - a.dataset.year || byAuthor(a, b),
    oldest: (a, b) => a.dataset.year - b.dataset.year || byAuthor(a, b),
    author: (a, b) => byAuthor(a, b) || b.dataset.year - a.dataset.year,
  };

  // The address carries the filter, so that a narrowed list can be linked to.
  const params = new URLSearchParams(location.search);
  for (const name of names) {
    const control = form.elements[name];
    const value = params.get(name);
    if (value === null) continue;
    const offered = control.tagName !== "SELECT" || Array.from(control.options).some((option) => option.value === value);
    if (offered) control.value = value;
  }

  const apply = () => {
    const words = fold(form.elements.q.value).split(/\s+/).filter(Boolean);
    const year = form.elements.year.value;
    const topic = form.elements.topic.value;
    let shown = 0;
    for (const entry of entries) {
      const match =
        (!year || entry.dataset.year === year) &&
        (!topic || entry.dataset.topics.split(" ").includes(topic)) &&
        words.every((word) => textOf(entry).includes(word));
      entry.hidden = !match;
      if (match) shown += 1;
    }
    const order = orders[form.elements.order.value] || orders.newest;
    for (const entry of entries.slice().sort(order)) list.appendChild(entry);
    count.textContent = shown === entries.length ? "" : `Showing ${shown} of ${entries.length} papers.`;
    empty.hidden = shown > 0;

    const next = new URLSearchParams();
    for (const name of names) {
      const value = form.elements[name].value;
      if (value && !(name === "order" && value === "newest")) next.set(name, value);
    }
    const query = next.toString();
    history.replaceState(null, "", location.pathname + (query ? "?" + query : "") + location.hash);
  };

  form.hidden = false;
  form.addEventListener("input", apply);
  form.addEventListener("submit", (event) => event.preventDefault());
  apply();
})();

// On an article, intersect the statement numbers in the chosen rows. Keep the whole
// table and its key intact so the reader can follow each match across the other parts.
(() => {
  const filter = document.getElementById("parts-filter");
  if (!filter) return;
  const toc = document.querySelector(".toc ol");
  if (toc) {
    const link = document.createElement("a");
    link.href = "#parts";
    link.textContent = "Under which conditions";
    toc.appendChild(document.createElement("li")).appendChild(link);
  }
  const add = document.getElementById("parts-add");
  const apply = document.getElementById("parts-apply");
  const options = new Map(Array.from(add.querySelectorAll("optgroup option"), (option) => [option.value, option]));
  const clear = document.getElementById("parts-clear");
  const choices = document.getElementById("parts-choices");
  const count = document.getElementById("parts-count");
  const statements = Array.from(document.querySelector(".parts-statements").children);
  const links = document.querySelectorAll(".parts-of-topic .part-numbers a");
  const matches = document.createElement("ol");
  matches.className = "parts-statements";
  filter.appendChild(matches);

  // Links use names, since the statement numbers can change with every new result.
  const requested = new URLSearchParams(location.search).getAll("under");
  const selected = new Set(requested.filter((key) => options.has(key)));
  const update = (save) => {
    // A joint condition can appear under two parts. Disable it in both groups.
    add.value = "";
    apply.disabled = true;
    clear.disabled = !selected.size;
    for (const option of add.options) option.disabled = selected.has(option.value);
    choices.replaceChildren();
    const rows = [];
    for (const key of selected) {
      const option = options.get(key);
      rows.push(new Set(option.dataset.statements.split(" ")));
      const remove = document.createElement("button");
      remove.type = "button";
      remove.textContent = option.textContent + " ×";
      remove.setAttribute("aria-label", "Remove " + option.textContent);
      remove.addEventListener("click", () => {
        selected.delete(key);
        update(true);
        add.focus();
      });
      choices.appendChild(remove);
    }
    const found = new Set();
    matches.replaceChildren();
    if (selected.size) {
      statements.forEach((statement, i) => {
        const number = String(i + 1);
        if (!rows.every((row) => row.has(number))) return;
        found.add(number);
        const item = statement.cloneNode(true);
        item.value = i + 1;
        item.querySelector("a").hash = "setting";
        matches.appendChild(item);
      });
    }
    for (const link of links) link.classList.toggle("part-match", found.has(link.textContent));
    matches.hidden = !found.size;
    count.textContent = "";
    if (found.size) {
      count.textContent = `Showing ${found.size} of ${statements.length} statements. Their numbers are highlighted below.`;
    } else if (selected.size) {
      count.textContent = "No statement on this page lists all these conditions. Try removing one.";
    }
    if (save) {
      const url = new URL(location.href);
      url.searchParams.delete("under");
      for (const key of selected) url.searchParams.append("under", key);
      url.hash = "parts";
      history.replaceState(null, "", url);
    } else if (requested.some((key) => !options.has(key))) {
      count.textContent += " Some conditions in the link are no longer listed here.";
    }
  };
  add.addEventListener("change", () => {
    apply.disabled = !add.value;
  });
  apply.addEventListener("click", () => {
    if (!add.value) return;
    selected.add(add.value);
    update(true);
    add.focus();
  });
  clear.addEventListener("click", () => {
    selected.clear();
    update(true);
    add.focus();
  });
  filter.hidden = false;
  update(false);
})();

// Tables that sort by a column when its heading is pressed. A cell gives what it sorts by in
// `data-sort`; a column whose heading says `data-type="number"` sorts as numbers, and a cell
// with nothing to sort by goes last in either direction.
(() => {
  for (const table of document.querySelectorAll("table.sortable")) {
    const head = table.tHead.rows[table.tHead.rows.length - 1];
    const body = table.tBodies[0];
    for (const th of Array.from(head.cells)) {
      if (th.dataset.nosort !== undefined) continue;
      const button = document.createElement("button");
      button.type = "button";
      button.className = "sort";
      while (th.firstChild) button.appendChild(th.firstChild);
      th.appendChild(button);
      button.addEventListener("click", () => {
        const ascending = th.getAttribute("aria-sort") !== "ascending";
        for (const other of head.cells) other.removeAttribute("aria-sort");
        th.setAttribute("aria-sort", ascending ? "ascending" : "descending");
        const at = th.cellIndex;
        const numeric = th.dataset.type === "number";
        const key = (row) => {
          const cell = row.cells[at];
          return cell ? (cell.dataset.sort ?? cell.textContent.trim().toLowerCase()) : "";
        };
        const rows = Array.from(body.rows);
        rows.sort((a, b) => {
          const x = key(a);
          const y = key(b);
          if (x === "" || y === "") return (x === "") - (y === "");
          const order = numeric ? parseFloat(x) - parseFloat(y) : x.localeCompare(y);
          return ascending ? order : -order;
        });
        for (const row of rows) body.appendChild(row);
      });
    }
  }
})();

// The catalogue: tick entries of a family and see them side by side, property by property, with
// the properties in which they differ marked. The address keeps the entries, as
// `?compare=deepseek-v3,qwen3-235b-a22b`, so that a comparison can be linked to.
(() => {
  const table = document.getElementById("catalogue-table");
  const panel = document.getElementById("catalogue-compare");
  if (!table || !panel) return;
  const tools = document.getElementById("catalogue-tools");
  const compareButton = document.getElementById("compare-button");
  const clearButton = document.getElementById("compare-clear");
  const count = document.getElementById("compare-count");
  const differOnly = document.getElementById("compare-differ");
  const holder = document.getElementById("compare-table");
  const link = document.getElementById("compare-link");
  const slug = (text) =>
    text
      .toLowerCase()
      .split(/[^a-z0-9]+/)
      .filter(Boolean)
      .join("-");

  // A column of boxes to tick, before the names.
  const heads = Array.from(table.tHead.rows);
  heads.forEach((row, k) => {
    const cell = document.createElement(k === heads.length - 1 ? "th" : "td");
    if (k === heads.length - 1) {
      cell.scope = "col";
      cell.className = "pick";
      cell.dataset.nosort = "";
      const words = document.createElement("span");
      words.className = "sr-only";
      words.textContent = "Compare";
      cell.appendChild(words);
    }
    row.insertBefore(cell, row.firstChild);
  });
  const rows = Array.from(table.tBodies[0].rows);
  for (const row of rows) {
    const cell = document.createElement("td");
    cell.className = "pick";
    const box = document.createElement("input");
    box.type = "checkbox";
    box.setAttribute("aria-label", "Compare " + row.dataset.name);
    box.addEventListener("change", () => {
      row.classList.toggle("picked", box.checked);
      update();
    });
    cell.appendChild(box);
    row.insertBefore(cell, row.firstChild);
  }
  const ticked = () => Array.from(table.tBodies[0].rows).filter((row) => row.querySelector(".pick input").checked);
  const update = () => {
    const n = ticked().length;
    compareButton.disabled = n < 2;
    clearButton.disabled = n === 0;
    count.textContent = n === 0 ? "" : n === 1 ? "1 entry ticked" : n + " entries ticked";
  };

  const remember = (chosen) => {
    const params = new URLSearchParams(location.search);
    if (chosen.length) params.set("compare", chosen.map((row) => row.dataset.slug).join(","));
    else params.delete("compare");
    const query = params.toString().replace(/%2C/g, ",");
    history.replaceState(null, "", location.pathname + (query ? "?" + query : "") + location.hash);
    link.href = location.href;
  };

  const show = (focus) => {
    const chosen = ticked();
    if (!chosen.length) return;
    const last = table.tHead.rows[table.tHead.rows.length - 1];
    const props = Array.from(last.cells).filter((th) => th.dataset.key !== undefined);
    const out = document.createElement("table");
    out.className = "compare-table";
    const caption = document.createElement("caption");
    caption.className = "sr-only";
    caption.textContent = "The ticked entries side by side, one column for each";
    out.appendChild(caption);
    const thead = out.createTHead();
    const top = thead.insertRow();
    const corner = document.createElement("th");
    corner.scope = "col";
    corner.textContent = "Property";
    top.appendChild(corner);
    for (const row of chosen) {
      const th = document.createElement("th");
      th.scope = "col";
      const name = row.querySelector("th a");
      if (name) th.appendChild(name.cloneNode(true));
      else th.textContent = row.dataset.name;
      top.appendChild(th);
    }
    const tbody = out.createTBody();
    let group = null;
    let groupRow = null;
    for (const prop of props) {
      if (prop.dataset.group && prop.dataset.group !== group) {
        group = prop.dataset.group;
        groupRow = tbody.insertRow();
        groupRow.className = "compare-group same";
        const th = document.createElement("th");
        th.scope = "colgroup";
        th.colSpan = chosen.length + 1;
        th.textContent = group;
        groupRow.appendChild(th);
      }
      const cells = chosen.map((row) => row.cells[prop.cellIndex]);
      const known = new Set(cells.map((cell) => cell.dataset.value).filter((value) => value));
      const differ = known.size > 1;
      const tr = tbody.insertRow();
      tr.className = differ ? "differ" : "same";
      if (differ && groupRow) groupRow.className = "compare-group";
      const th = document.createElement("th");
      th.scope = "row";
      th.textContent = prop.textContent.trim();
      if (differ) {
        const mark = document.createElement("span");
        mark.className = "differ-mark";
        mark.title = "The entries differ here";
        mark.setAttribute("aria-label", "differs");
        mark.textContent = "≠";
        th.appendChild(mark);
      }
      tr.appendChild(th);
      for (const cell of cells) {
        const td = document.createElement("td");
        if (cell.classList.contains("num")) td.className = "num";
        for (const child of cell.childNodes) td.appendChild(child.cloneNode(true));
        tr.appendChild(td);
      }
    }
    holder.replaceChildren(out);
    panel.hidden = false;
    remember(chosen);
    if (focus) document.getElementById("compare-title").focus();
  };

  tools.hidden = false;
  for (const hint of document.querySelectorAll(".compare-hint")) hint.hidden = false;
  compareButton.addEventListener("click", () => show(true));
  clearButton.addEventListener("click", () => {
    for (const row of rows) {
      row.querySelector(".pick input").checked = false;
      row.classList.remove("picked");
    }
    panel.hidden = true;
    holder.replaceChildren();
    remember([]);
    update();
  });
  differOnly.addEventListener("change", () => panel.classList.toggle("only-differences", differOnly.checked));

  // The entries that the address names.
  const asked = (new URLSearchParams(location.search).get("compare") || "").split(",").map(slug).filter(Boolean);
  for (const row of rows) {
    if (asked.includes(row.dataset.slug)) {
      row.querySelector(".pick input").checked = true;
      row.classList.add("picked");
    }
  }
  update();
  if (ticked().length) show(false);
})();

// The part of the tool that runs here, compiled to WebAssembly. It is fetched once, when a page
// first needs it.
const wasmModule = (() => {
  let module = null;
  const load = () =>
    module ||
    (module = fetch((document.body.dataset.prefix || "") + "assets/dlt.wasm?v=" + (document.body.dataset.stamp || ""))
      .then((response) => (response.ok ? response.arrayBuffer() : Promise.reject(new Error("no module"))))
      .then((bytes) => WebAssembly.instantiate(bytes, {}))
      .then((result) => result.instance.exports));

  // Text in, text out. The memory may move whenever the module runs, so each step looks at
  // it afresh. The answer is what follows "ok"; anything else is an error.
  const call = (wasm, request) => {
    const bytes = new TextEncoder().encode(request);
    const input = wasm.dlt_alloc(bytes.length);
    new Uint8Array(wasm.memory.buffer, input, bytes.length).set(bytes);
    const output = wasm.dlt_call(input, bytes.length);
    const length = new DataView(wasm.memory.buffer).getUint32(output, true);
    const answer = new TextDecoder().decode(new Uint8Array(wasm.memory.buffer, output + 4, length));
    wasm.dlt_free(output, length + 4);
    if (!answer.startsWith("ok\n")) throw new Error(answer);
    return answer.slice(3);
  };
  return { load, call };
})();

// The index of the search, fetched once and handed to the module once, for everything on the
// page that searches. It gives the module with the index in it, or without the module the index
// as text.
const searchIndex = (() => {
  let asked = null;
  return () =>
    asked ||
    // The index changes with every note, so the page does not name a version of it: the browser
    // asks whether the one it has is still the newest, and fetches it again only if it is not.
    (asked = fetch((document.body.dataset.prefix || "") + "search-index.txt", { cache: "no-cache" })
      .then((response) => (response.ok ? response.text() : Promise.reject(new Error("no index"))))
      .then((index) =>
        wasmModule
          .load()
          .then((wasm) => {
            wasmModule.call(wasm, "search\nload\n" + index);
            return { wasm, index };
          })
          .catch(() => ({ wasm: null, index })),
      )
      .catch((error) => {
        // An index that did not arrive is asked for again the next time.
        asked = null;
        throw error;
      }));
})();

// Search. The engine is the tool's own, compiled to WebAssembly, so that the site finds what
// `dlt search` finds. It is handed the index of the site once, when the reader first turns to
// a search box, and answers each search with the list to show, as HTML.
(() => {
  const prefix = document.body.dataset.prefix || "";
  const input = document.getElementById("search-input");
  const list = document.getElementById("search-results");
  const box = document.getElementById("search-page-input");
  const results = document.getElementById("search-page-results");
  if (!(input && list) && !(box && results)) return;

  // Without the module, the names and the summaries are still looked through for the words as
  // they were typed. The index begins with one line for each page, its parts between tabs.
  const plain = (index) => {
    const lines = index.split("\n");
    const docs = lines.slice(2, 2 + Number(lines[1])).map((line) => line.split("\t"));
    const escape = (text) => text.replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[c]);
    return (request) => {
      const asked = {};
      request.split("\n").forEach((line) => (asked[line.slice(0, line.indexOf("="))] = line.slice(line.indexOf("=") + 1)));
      const words = asked.q.toLowerCase().split(" ").filter(Boolean);
      if (!words.length) return "";
      const rank = ([title, , , group, , , summary, aliases]) => {
        if (asked.in && group !== asked.in) return -1;
        const name = (title + " " + aliases).toLowerCase();
        if (words.every((word) => name.includes(word))) return name.startsWith(words[0]) ? 0 : 1;
        return words.every((word) => (name + " " + summary.toLowerCase()).includes(word)) ? 2 : -1;
      };
      const page = asked.shape === "page";
      const found = docs
        .map((doc) => ({ doc, rank: rank(doc) }))
        .filter((hit) => hit.rank >= 0)
        .sort((a, b) => a.rank - b.rank || a.doc[0].length - b.doc[0].length);
      const items = found
        .slice(0, Number(asked.limit) || 8)
        .map(({ doc: [title, kind, , , address, , summary] }) => {
          const name = `<a href="${escape(asked.prefix + address)}"><span class="name">${escape(title)}</span>`;
          const what = `<span class="kind">${escape(kind)}</span>`;
          return page
            ? `<li>${name}</a> ${what}<p class="desc">${escape(summary)}</p></li>`
            : `<li>${name}${what}<span class="desc">${escape(summary)}</span></a></li>`;
        })
        .join("");
      if (!page) return items || '<li class="empty">Nothing matches.</li>';
      const count = `<p class="search-count">${found.length || "No"} results for <q>${escape(asked.q)}</q></p>`;
      const note = '<p class="search-hint">Your browser did not load the search itself, so only whole words in names and summaries are found.</p>';
      return count + `<ol class="search-hits">${items}</ol>` + note;
    };
  };

  let engine = null;
  const ready = () =>
    engine ||
    (engine = searchIndex()
      .then(({ wasm, index }) => (wasm ? (request) => wasmModule.call(wasm, "search\nfind\n" + request) : plain(index)))
      .catch((error) => {
        engine = null;
        throw error;
      }));
  const find = (query, options) =>
    ready().then((ask) => ask(["q=" + query.replace(/\s+/g, " ").trim(), "prefix=" + prefix, ...options].join("\n")));

  // The box at the top of every page: the best matches under it while the reader types.
  if (input && list) {
    let asked = 0;
    let active = -1;
    const links = () => [...list.querySelectorAll("a")];
    const mark = () => links().forEach((link, i) => link.parentElement.classList.toggle("active", i === active));
    const close = () => {
      asked += 1;
      list.hidden = true;
      list.replaceChildren();
      active = -1;
    };
    const show = (html) => {
      list.innerHTML = html;
      list.hidden = !html;
      // Enter opens the first of them.
      active = list.querySelector("li:not(.more) > a") ? 0 : -1;
      mark();
    };
    const update = () => {
      const query = input.value.trim();
      if (!query) return close();
      const mine = ++asked;
      find(query, ["shape=menu", "limit=8"]).then(
        (html) => mine === asked && show(html),
        () => mine === asked && show('<li class="empty">The search could not be loaded.</li>'),
      );
    };
    input.addEventListener("input", update);
    input.addEventListener("focus", update);
    // The index is on its way before the first letter is typed.
    input.addEventListener("focus", () => ready().catch(() => {}), { once: true });
    input.addEventListener("keydown", (event) => {
      const found = links();
      if ((event.key === "ArrowDown" || event.key === "ArrowUp") && found.length) {
        event.preventDefault();
        active = (active + (event.key === "ArrowDown" ? 1 : -1) + found.length) % found.length;
        mark();
        found[active].scrollIntoView({ block: "nearest" });
      } else if (event.key === "Escape") {
        close();
      }
    });
    // Enter opens the match that is marked. With none, the form leads to the page of results.
    input.form.addEventListener("submit", (event) => {
      const chosen = links()[active];
      if (chosen || !input.value.trim()) event.preventDefault();
      if (chosen) window.location.href = chosen.href;
    });
    const closeOutside = (event) => {
      if (!input.form.contains(event.target)) close();
    };
    document.addEventListener("click", closeOutside);
    document.addEventListener("focusin", closeOutside);
  }

  // The page of results. What is looked for is in the address, so that a search is a link
  // like any other and the way back leads to the search before.
  if (box && results) {
    const help = results.innerHTML;
    const title = document.title;
    const read = () => {
      const given = new URLSearchParams(window.location.search);
      return { q: given.get("q") || "", in: given.get("in") || "" };
    };
    const address = ({ q, in: group }) => {
      const given = new URLSearchParams();
      if (q.trim()) given.set("q", q.trim());
      if (q.trim() && group) given.set("in", group);
      const text = given.toString();
      return window.location.pathname + (text ? "?" + text : "");
    };
    let state = read();
    let asked = 0;
    let settled = 0;
    const show = () => {
      const mine = ++asked;
      const query = state.q.trim();
      document.title = query ? query + " · " + title : title;
      if (!query) return void (results.innerHTML = help);
      find(query, ["shape=page", "limit=60", "in=" + state.in]).then(
        (html) => mine === asked && (results.innerHTML = html),
        () =>
          mine === asked &&
          (results.innerHTML = `<p class="search-hint">The search could not be loaded. Every page is listed under <a href="${prefix}all/">All pages</a>.</p>`),
      );
    };
    const arrive = () => {
      clearTimeout(settled);
      state = read();
      box.value = state.q;
      show();
    };
    // The results follow the typing at once, the address once the typing pauses.
    box.addEventListener("input", () => {
      state = { q: box.value, in: state.in };
      show();
      clearTimeout(settled);
      settled = setTimeout(() => window.history.replaceState(null, "", address(state)), 400);
    });
    box.form.addEventListener("submit", (event) => {
      event.preventDefault();
      clearTimeout(settled);
      window.history.replaceState(null, "", address(state));
    });
    // A link to another search, as the choice of a type is one, is followed without leaving.
    results.addEventListener("click", (event) => {
      const link = event.target.closest("a");
      if (!link || event.button || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
      const to = new URL(link.href);
      if (to.origin !== window.location.origin || to.pathname !== window.location.pathname || to.hash) return;
      event.preventDefault();
      clearTimeout(settled);
      window.history.pushState(null, "", to.pathname + to.search);
      arrive();
      window.scrollTo(0, 0);
    });
    window.addEventListener("popstate", arrive);
    arrive();
  }

  // A slash, or Ctrl or Command with K, leads to the search box from anywhere on the page.
  const target = box || input;
  document.addEventListener("keydown", (event) => {
    const typing = /^(INPUT|TEXTAREA|SELECT)$/.test(event.target.tagName) || event.target.isContentEditable;
    const slash = event.key === "/" && !typing && !event.ctrlKey && !event.metaKey && !event.altKey;
    const chord = event.key.toLowerCase() === "k" && (event.ctrlKey || event.metaKey) && !event.altKey && !event.shiftKey;
    if (!slash && !chord) return;
    event.preventDefault();
    target.focus();
    target.select();
  });
})();

// A page that fills the window goes back to where the reader came from, when that was a page
// of this site: the place in that page is kept. Otherwise the link leads to the page it names.
document.querySelectorAll("a[data-back]").forEach((link) => {
  let from = null;
  try {
    from = new URL(document.referrer);
  } catch {
    return;
  }
  if (from.origin !== window.location.origin || from.pathname === window.location.pathname || window.history.length < 2) return;
  if (from.pathname !== new URL(link.href).pathname) link.lastChild.textContent = " Back";
  link.addEventListener("click", (event) => {
    if (event.button !== 0 || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
    event.preventDefault();
    window.history.back();
  });
});

// Figures. An article shows a figure as a card that opens the figure's own page. There the
// window holds the whole figure, and this script gives the picture all the room that is left.
// It adds the readout under the pointer, lets the reader move the picture and zoom it, and
// works the controls. Whatever changes is drawn by the code that drew the figure when the site
// was built, compiled to WebAssembly.
(() => {
  const view = document.querySelector(".fv[data-figure]");
  if (!view) return;
  const body = view.querySelector(".fig-body");
  if (!body) return;
  const SVG = "http://www.w3.org/2000/svg";
  const shape = (name, attributes) => {
    const element = document.createElementNS(SVG, name);
    Object.entries(attributes).forEach(([key, value]) => element.setAttribute(key, value));
    return element;
  };
  const picture = () => body.querySelector("svg.fig");
  // A point of the window in the coordinates of the picture.
  const local = (svg, x, y) => {
    const matrix = svg.getScreenCTM();
    if (!matrix) return [0, 0];
    const point = new DOMPoint(x, y).matrixTransform(matrix.inverse());
    return [point.x, point.y];
  };

  // What the picture says about itself: where the plot is, which part of the plane it shows,
  // and the values at each position. While the reader moves the picture there is no readout.
  let data = null;
  let moving = false;
  let hide = () => {};

  // The readout: a line at the nearest position on the horizontal axis, a dot on each series
  // and a box with every value there. It also follows the arrow keys when the picture has
  // the focus. Everything it shows is in the table of the figure as well.
  const attach = () => {
    const svg = picture();
    data = null;
    hide = () => {};
    if (!svg) return;
    try {
      data = JSON.parse(svg.dataset.hover);
    } catch {
      return;
    }
    if (!data.rows.length) return;
    const [, top, , height] = data.plot;
    const rows = data.rows;
    const cross = shape("g", { class: "fig-cross", visibility: "hidden" });
    const line = shape("line", { y1: top, y2: top + height });
    cross.append(line);
    const dots = data.series.map((series) => {
      const dot = shape("circle", { class: "s" + series.slot, r: 4.5 });
      cross.append(dot);
      return dot;
    });
    svg.append(cross);
    const tip = document.createElement("div");
    tip.className = "fig-tip";
    tip.hidden = true;
    body.append(tip);

    let current = -1;
    hide = () => {
      current = -1;
      cross.setAttribute("visibility", "hidden");
      tip.hidden = true;
    };
    const show = (index) => {
      if (index === current) return;
      current = index;
      const row = rows[index];
      line.setAttribute("x1", row.x);
      line.setAttribute("x2", row.x);
      const head = document.createElement("div");
      head.className = "fig-tip-head";
      head.textContent = row.label;
      tip.replaceChildren(head);
      row.values.forEach((value, i) => {
        const series = data.series[i];
        const at = value && series.mark !== "area" ? value[0] : null;
        dots[i].setAttribute("visibility", at === null ? "hidden" : "inherit");
        if (at !== null) {
          dots[i].setAttribute("cx", row.x);
          dots[i].setAttribute("cy", at);
        }
        if (!value) return;
        const entry = document.createElement("div");
        entry.className = "fig-tip-row";
        const key = document.createElement("span");
        key.className = "fig-key fig-key-" + series.mark + " s" + series.slot;
        const number = document.createElement("strong");
        number.textContent = value[1];
        const name = document.createElement("span");
        name.textContent = series.name;
        entry.append(key, number, name);
        tip.append(entry);
      });
      cross.setAttribute("visibility", "visible");
      tip.hidden = false;
      // Beside the line, on the side that has room; over the line where neither side has.
      const matrix = svg.getScreenCTM();
      if (!matrix) return;
      const frame = body.getBoundingClientRect();
      const at = new DOMPoint(row.x, top + 6).matrixTransform(matrix);
      const x = at.x - frame.left;
      const room = frame.width - tip.offsetWidth;
      const beside = x + 14 <= room ? x + 14 : x - 14 - tip.offsetWidth;
      tip.style.left = Math.max(0, Math.min(beside >= 0 ? beside : x - tip.offsetWidth / 2, room)) + "px";
      tip.style.top = Math.max(0, at.y - frame.top) + "px";
    };
    const nearest = (event) => {
      const [x] = local(svg, event.clientX, event.clientY);
      let best = 0;
      rows.forEach((row, i) => {
        if (Math.abs(row.x - x) < Math.abs(rows[best].x - x)) best = i;
      });
      return best;
    };
    svg.addEventListener("pointermove", (event) => {
      if (!moving) show(nearest(event));
    });
    svg.addEventListener("pointerdown", (event) => show(nearest(event)));
    svg.addEventListener("pointerleave", hide);
    svg.addEventListener("blur", hide);
    svg.addEventListener("keydown", (event) => {
      if (event.shiftKey) return;
      const last = rows.length - 1;
      const from = current < 0 ? Math.floor(last / 2) : current;
      const to = { ArrowLeft: from - 1, ArrowRight: from + 1, Home: 0, End: last }[event.key];
      if (event.key === "Escape") hide();
      if (to === undefined) return;
      event.preventDefault();
      show(Math.min(last, Math.max(0, to)));
    });
  };
  attach();

  // From here on the window holds the whole figure. What does not fit beside the picture is
  // on a sheet that the reader opens.
  view.classList.add("fv-live");
  const sheet = view.querySelector(".fv-sheet");
  const more = view.querySelector(".fv-more");
  if (sheet && more) {
    const open = (yes) => {
      sheet.classList.toggle("open", yes);
      more.setAttribute("aria-expanded", yes);
      (yes ? sheet : more).focus({ preventScroll: true });
    };
    more.addEventListener("click", () => open(!sheet.classList.contains("open")));
    const close = sheet.querySelector(".fv-close");
    if (close) {
      close.addEventListener("click", () => open(false));
      close.hidden = false;
    }
    document.addEventListener("keydown", (event) => {
      if (event.key === "Escape" && sheet.classList.contains("open")) open(false);
    });
    more.hidden = false;
  }
  if (!window.WebAssembly) return;

  // The controls: a slider for a range, and a choice among a few steps. The address of the
  // page carries what they are set to and the part of the picture that is shown, so that a
  // figure can be linked to as the reader sees it.
  const form = view.querySelector(".fig-controls");
  const sliders = form ? [...form.querySelectorAll("input[type=range]")] : [];
  const choices = form ? [...form.querySelectorAll("input[type=radio]")] : [];
  const asked = new URLSearchParams(window.location.search);
  let seed = Math.max(0, Math.floor(Number(asked.get("seed")) || 0));
  sliders.forEach((input) => {
    if (asked.has(input.name) && Number.isFinite(Number(asked.get(input.name)))) input.value = asked.get(input.name);
    const output = input.parentElement.querySelector("output");
    if (output) output.textContent = input.value;
  });
  choices.forEach((input) => {
    if (asked.get(input.name) === input.value) input.checked = true;
  });
  const settings = () => [
    ...sliders.map((input) => [input.name, input.value, input.defaultValue]),
    ...choices.filter((input) => input.checked).map((input) => [input.name, input.value, input.defaultChecked ? input.value : null]),
  ];
  // The part of the plane that the reader asked for, as the ends of the horizontal and of the
  // vertical axis, or null for what the figure shows itself.
  const ENDS = ["x0", "x1", "y0", "y1"];
  let want = ENDS.map((name) => Number(asked.get(name) || NaN));
  if (!want.every(Number.isFinite)) want = null;
  const remember = () => {
    const query = new URLSearchParams();
    settings().forEach(([name, value, usual]) => {
      if (value !== usual) query.set(name, value);
    });
    if (seed) query.set("seed", seed);
    if (want) ENDS.forEach((name, i) => query.set(name, Number(want[i].toPrecision(6))));
    const text = query.toString();
    window.history.replaceState(null, "", window.location.pathname + (text ? "?" + text : ""));
  };
  let pending = 0;
  const later = () => {
    clearTimeout(pending);
    pending = setTimeout(remember, 250);
  };

  wasmModule
    .load()
    .then((wasm) => {
      // A figure written as formulas in a note is handed to the module before it is drawn.
      if (view.dataset.spec) {
        try {
          wasmModule.call(wasm, "define\n" + view.dataset.spec);
        } catch {
          return;
        }
      }
      const legend = view.querySelector(".fv-legend");
      const table = view.querySelector(".fv-table");
      const buttons = view.querySelector(".fv-zoom");
      const whole = buttons && buttons.querySelector("[data-zoom=home]");

      // Every change is drawn once, with the next frame: the picture alone when the view or
      // the room has changed, and the legend and the table with it when a control has.
      let size = "";
      let due = 0;
      const draw = () => {
        const part = due > 1 ? "all" : "picture";
        due = 0;
        if (!body.clientWidth || !body.clientHeight) return;
        const request = ["figure", view.dataset.figure, "part=" + part, "seed=" + seed];
        request.push("width=" + body.clientWidth, "height=" + body.clientHeight);
        settings().forEach(([name, value]) => request.push(name + "=" + value));
        if (want) ENDS.forEach((name, i) => request.push(name + "=" + want[i]));
        let answer;
        try {
          answer = wasmModule.call(wasm, request.join("\n"));
        } catch {
          return;
        }
        size = body.clientWidth + " " + body.clientHeight;
        const focused = body.contains(document.activeElement);
        // The answer is markup that the module wrote and escaped itself.
        const parts = document.createElement("template");
        parts.innerHTML = answer;
        const key = parts.content.querySelector(".fig-legend");
        const numbers = parts.content.querySelector(".fig-table");
        if (key && legend) legend.replaceChildren(key);
        if (numbers && table) {
          numbers.open = !!table.querySelector("details[open]");
          table.replaceChildren(numbers);
        }
        body.replaceChildren(...parts.content.querySelectorAll("svg.fig"));
        attach();
        // What was asked for is not always what can be shown: the picture says what it shows.
        if (data) want = data.moved ? [...data.x.at, ...data.y.at] : null;
        if (whole) whole.disabled = !want;
        if (focused && picture()) picture().focus({ preventScroll: true });
      };
      const redraw = (all) => {
        if (!due) requestAnimationFrame(draw);
        due = Math.max(due, all ? 2 : 1);
      };

      // Moving and zooming. A stretch of an axis is scaled by `k` around the point at the
      // fraction `u` of it, and then moved by the fraction `d` of its new length. On a
      // logarithmic axis all of this happens to the logarithms.
      const stretch = (axis, at, u, k, d) => {
        const [to, from] = axis.log ? [Math.log, Math.exp] : [(value) => value, (value) => value];
        const [low, high] = [to(at[0]), to(at[1])];
        const length = (high - low) * k;
        const start = low + u * (high - low) - (u + d) * length;
        return [from(start), from(start + length)];
      };
      const now = () => {
        const at = want || [...data.x.at, ...data.y.at];
        return { x: at.slice(0, 2), y: at.slice(2) };
      };
      const go = (from, [u, v], [kx, ky], [dx, dy]) => {
        want = [...stretch(data.x, from.x, u, kx, dx), ...stretch(data.y, from.y, v, ky, dy)];
        hide();
        redraw(false);
      };
      const zoom = (k) => {
        if (data) go(now(), [0.5, 0.5], [k, k], [0, 0]);
        later();
      };
      const home = () => {
        want = null;
        redraw(false);
        later();
      };

      // The wheel zooms around the pointer. Over the numbers of an axis it changes that axis alone.
      body.addEventListener(
        "wheel",
        (event) => {
          const svg = picture();
          if (!svg || !data) return;
          event.preventDefault();
          const [x, y] = local(svg, event.clientX, event.clientY);
          const [left, top, width, height] = data.plot;
          const turned = event.deltaY * (event.deltaMode === 1 ? 16 : 1) * (event.ctrlKey ? 0.01 : 0.0015);
          const k = Math.exp(Math.max(-0.7, Math.min(0.7, turned)));
          const [beside, below] = [x < left, y > top + height];
          const u = Math.min(1, Math.max(0, (x - left) / width));
          const v = Math.min(1, Math.max(0, 1 - (y - top) / height));
          go(now(), [u, v], [beside && !below ? 1 : k, below && !beside ? 1 : k], [0, 0]);
          later();
        },
        { passive: false },
      );

      // Dragging moves the picture; two fingers zoom it around the point between them. The
      // view is always worked out from where the gesture began, so that it cannot drift.
      const fingers = new Map();
      let grip = null;
      const between = () => {
        const points = [...fingers.values()];
        const centre = [0, 1].map((i) => points.reduce((sum, point) => sum + point[i], 0) / points.length);
        const apart = points.length < 2 ? 0 : Math.hypot(points[0][0] - points[1][0], points[0][1] - points[1][1]);
        return [centre, apart];
      };
      const hold = () => {
        const svg = picture();
        const matrix = svg && svg.getScreenCTM();
        if (!matrix || !data) return (grip = null);
        const [centre, apart] = between();
        const [x, y] = local(svg, centre[0], centre[1]);
        const [left, top, width, height] = data.plot;
        grip = {
          from: now(),
          centre,
          apart,
          at: [(x - left) / width, 1 - (y - top) / height],
          size: [width * matrix.a, height * matrix.d],
          dragged: !!grip && grip.dragged,
        };
      };
      body.addEventListener("pointerdown", (event) => {
        if (event.button !== 0 || !event.target.closest("svg.fig")) return;
        fingers.set(event.pointerId, [event.clientX, event.clientY]);
        hold();
      });
      body.addEventListener("pointermove", (event) => {
        if (!grip || !fingers.has(event.pointerId)) return;
        fingers.set(event.pointerId, [event.clientX, event.clientY]);
        const [centre, apart] = between();
        const [dx, dy] = [centre[0] - grip.centre[0], centre[1] - grip.centre[1]];
        if (!grip.dragged && fingers.size < 2 && Math.hypot(dx, dy) < 4) return;
        if (!grip.dragged) {
          grip.dragged = true;
          moving = true;
          view.classList.add("moving");
          try {
            body.setPointerCapture(event.pointerId);
          } catch {
            // The pointer is gone already; its release ends the gesture.
          }
        }
        const k = grip.apart && apart ? grip.apart / apart : 1;
        go(grip.from, grip.at, [k, k], [dx / grip.size[0], -dy / grip.size[1]]);
      });
      const release = (event) => {
        if (!fingers.delete(event.pointerId)) return;
        if (fingers.size) return hold();
        if (grip && grip.dragged) later();
        grip = null;
        moving = false;
        view.classList.remove("moving");
      };
      body.addEventListener("pointerup", release);
      body.addEventListener("pointercancel", release);
      body.addEventListener("dblclick", (event) => {
        if (event.target.closest("svg.fig")) home();
      });

      // The keyboard: + and - zoom, Shift with an arrow key moves, 0 shows the whole figure.
      // The arrow keys alone step along the values, as above.
      body.addEventListener("keydown", (event) => {
        if (!data || event.ctrlKey || event.metaKey || event.altKey) return;
        const step = event.shiftKey && { ArrowLeft: [0.15, 0], ArrowRight: [-0.15, 0], ArrowUp: [0, -0.15], ArrowDown: [0, 0.15] }[event.key];
        if (step) {
          go(now(), [0, 0], [1, 1], step);
          later();
        } else if (event.key === "+" || event.key === "=") zoom(1 / 1.4);
        else if (event.key === "-" || event.key === "_") zoom(1.4);
        else if (event.key === "0") home();
        else return;
        event.preventDefault();
      });
      if (buttons) {
        buttons.addEventListener("click", (event) => {
          const button = event.target.closest("button[data-zoom]");
          if (!button) return;
          if (button.dataset.zoom === "home") home();
          else zoom(button.dataset.zoom === "in" ? 1 / 1.5 : 1.5);
        });
        buttons.hidden = false;
      }

      if (form) {
        form.addEventListener("input", (event) => {
          const output = event.target.parentElement.querySelector("output");
          if (output) output.textContent = event.target.value;
          remember();
          redraw(true);
        });
        form.addEventListener("submit", (event) => event.preventDefault());
        const again = form.querySelector(".fig-resample");
        if (again)
          again.addEventListener("click", () => {
            seed += 1;
            remember();
            redraw(true);
          });
        form.hidden = false;
      }
      // The picture is drawn for the room it is given, so that its text keeps its size.
      due = 2;
      draw();
      new ResizeObserver(() => {
        if (body.clientWidth + " " + body.clientHeight !== size) redraw(false);
      }).observe(body);
    })
    .catch(() => {});
})();

// A drawing that is wider than the window scrolls sideways. It starts in the middle, where
// the neighbourhood of a page has the page itself.
document.querySelectorAll(".neighbourhood .graph-scroll").forEach((box) => {
  box.scrollLeft = (box.scrollWidth - box.clientWidth) / 2;
});

// The graph of all pages, over the whole window. Everything that decides what is seen is the
// tool's own, compiled to WebAssembly: where the view is, which pages and links are shown,
// dimmed or left out, which names have room, what is under the pointer, what is selected or
// dragged, and the path between two pages. Here the reader's actions are handed to it, and
// what it wrote into its memory is drawn with WebGL: the places of the pages are a texture,
// every link is drawn in one call and every page in one call, and the names it chose are
// written on a canvas over the picture. Without WebGL 2 or WebAssembly the page shows a small
// picture of the graph and leads to the list of all pages.
(() => {
  const frame = document.querySelector(".gx-frame");
  if (!frame) return;
  const main = frame.closest(".gx-main") || document.body;
  const canvas = frame.querySelector("canvas.gx");
  const overlay = frame.querySelector("canvas.gx-names");
  const still = main.querySelector(".gx-still[data-picture]");
  const prefix = document.body.dataset.prefix || "";

  const fallback = () => {
    frame.hidden = true;
    main.querySelectorAll(".gx-tools, .gx-zoom, .gx-panel, .gx-hint").forEach((part) => (part.hidden = true));
    if (!still || !still.hidden) return;
    const picture = document.createElement("img");
    picture.src = still.dataset.picture;
    picture.alt = "The graph of all pages as a small picture";
    still.prepend(picture);
    still.hidden = false;
  };
  const gl = window.WebAssembly && canvas && overlay && canvas.getContext("webgl2", { alpha: false, antialias: false, premultipliedAlpha: false });
  if (!gl) return fallback();
  const pen = overlay.getContext("2d");

  const got = (response) => (response.ok ? response : Promise.reject(new Error(response.statusText)));
  Promise.all([
    wasmModule.load(),
    fetch(frame.dataset.numbers).then(got).then((response) => response.arrayBuffer()),
    fetch(frame.dataset.names).then(got).then((response) => response.text()),
  ])
    .then(([wasm, numbers, names]) => explore(wasm, numbers, names))
    .catch(fallback);

  // The numbers that the module and this script share (see `dlt_graph::live` and
  // `dlt_graph::explore`).
  const BUFFER = { places: 0, nodes: 1, ends: 2, links: 3, labels: 4, view: 5, hover: 6, dirty: 7 };
  const CHANGED = { places: 1, nodes: 2, links: 4, panel: 8, more: 16, address: 32 };
  const STYLE = { faint: 1, strong: 2, community: 3 };
  const KEY = { ArrowLeft: 1, ArrowRight: 2, ArrowUp: 3, ArrowDown: 4, "+": 5, "=": 5, "-": 6, _: 6, 0: 7, Enter: 8, Escape: 9 };
  const OPEN = 2;

  // The shaders. A place is looked up in the texture by its number; the view is a handful of
  // numbers, so that moving it changes no buffer. What stands out is nearer than what is dimmed,
  // and the depth test keeps it in front whatever the order in which things are drawn.
  const common = (width) => `#version 300 es
precision highp float;
precision highp int;
uniform highp sampler2D u_places;
uniform vec4 u_camera; // the middle of the view, the zoom, and the share of its radius a dot is drawn at
uniform vec4 u_screen; // the size of the picture, the number of pages, the number of links
uniform vec4 u_layers; // how strongly the pages, their links and the communities are drawn; dots per pixel
const vec4 AWAY = vec4(2.0, 2.0, 2.0, 1.0);
vec2 place(int i) { return texelFetch(u_places, ivec2(i % ${width}, i / ${width}), 0).xy; }
vec2 screen(vec2 p) { return (p - u_camera.xy) * u_camera.z + 0.5 * u_screen.xy; }
vec4 clip(vec2 s, float depth) { return vec4(2.0 * s.x / u_screen.x - 1.0, 1.0 - 2.0 * s.y / u_screen.y, 2.0 * depth - 1.0, 1.0); }
// How much of a pixel lies within r of the middle: 1 inside, 0 outside, soft over one dot.
float within(float d, float r) { return clamp((r - d) * u_layers.w + 0.5, 0.0, 1.0); }
`;
  const LINK_VERTEX = `
layout(location = 0) in uvec2 a_ends;
layout(location = 1) in vec4 a_colour;
layout(location = 2) in float a_width;
layout(location = 3) in vec2 a_corner; // which end, and which side
out float v_across;
out float v_width;
out vec4 v_colour;
void main() {
  bool bridge = a_ends.x >= uint(u_screen.z);
  float alpha = a_colour.a * (bridge ? u_layers.z : u_layers.y);
  if (alpha < 0.004 || a_width <= 0.0) { gl_Position = AWAY; return; }
  vec2 a = screen(place(int(a_ends.x)));
  vec2 b = screen(place(int(a_ends.y)));
  float span = length(b - a);
  vec2 normal = span > 0.001 ? vec2(a.y - b.y, b.x - a.x) / span : vec2(0.0, 1.0);
  v_across = (a_corner.y * 2.0 - 1.0) * (0.5 * a_width + 1.0);
  v_width = a_width;
  v_colour = vec4(a_colour.rgb, alpha);
  gl_Position = clip(mix(a, b, a_corner.x) + normal * v_across, 0.55 + 0.4 * (1.0 - a_colour.a));
}`;
  const LINK_FRAGMENT = `
in float v_across;
in float v_width;
in vec4 v_colour;
out vec4 colour;
void main() {
  colour = vec4(v_colour.rgb, v_colour.a * within(abs(v_across), 0.5 * v_width));
  if (colour.a < 0.004) discard;
}`;
  const NODE_VERTEX = `
layout(location = 0) in vec4 a_colour;
layout(location = 1) in float a_radius;
layout(location = 2) in float a_ring;
layout(location = 3) in vec2 a_corner;
layout(location = 4) in uint a_id; // the page, or n + k for community k
out vec2 v_at;
out vec4 v_colour;
out vec3 v_size; // radius, ring, edge
flat out int v_community;
void main() {
  bool community = a_id >= uint(u_screen.z);
  float r = community ? a_radius * u_camera.z : max(a_radius * u_camera.w, 1.25);
  float alpha = a_colour.a * (community ? u_layers.z : u_layers.x);
  if (alpha < 0.004 || (community && r < 4.0)) { gl_Position = AWAY; return; }
  float ring = community ? 0.0 : a_ring;
  float edge = community || r < 3.0 ? 0.0 : 1.0;
  float reach = r + ring + edge + 1.0;
  v_at = (a_corner * 2.0 - 1.0) * reach;
  v_colour = vec4(a_colour.rgb, alpha);
  v_size = vec3(r, ring, edge);
  v_community = community ? 1 : 0;
  gl_Position = clip(screen(place(int(a_id))) + v_at, community ? 0.999 : 0.5 * (1.0 - a_colour.a));
}`;
  const NODE_FRAGMENT = `
uniform vec3 u_ink;
uniform vec3 u_paper;
in vec2 v_at;
in vec4 v_colour;
in vec3 v_size;
flat in int v_community;
out vec4 colour;
void main() {
  float d = length(v_at);
  float body = within(d, v_size.x);
  if (v_community == 1) {
    // A community is a faint cloud, thickest in its middle.
    float t = min(d / v_size.x, 1.0);
    colour = vec4(v_colour.rgb, v_colour.a * (1.0 - t * t) * (1.0 - t * t));
  } else {
    // A page is a dot, with a ring in the colour of the text when it is selected or pointed
    // at, and an edge in the colour of the background that sets it off from what is behind.
    float ring = within(d, v_size.x + v_size.y) - body;
    float edge = within(d, v_size.x + v_size.y + v_size.z) - body - ring;
    float cover = body + ring + edge;
    vec3 rgb = (v_colour.rgb * body + u_ink * ring + u_paper * edge) / max(cover, 0.0001);
    colour = vec4(rgb, v_colour.a * cover);
  }
  if (colour.a < 0.004) discard;
}`;

  // A name as the module measured it: at most thirty letters.
  const short = (text) => {
    const letters = Array.from(text);
    return letters.length <= 30 ? text : letters.slice(0, 29).join("").trimEnd() + "…";
  };
  const element = (tag, className, text) => {
    const made = document.createElement(tag);
    if (className) made.className = className;
    if (text !== undefined) made.textContent = text;
    return made;
  };

  const explore = (wasm, numbers, namesText) => {
    const arrived = performance.now();
    // The two files go to the module, which keeps them.
    const handOver = (bytes) => {
      const at = wasm.dlt_alloc(bytes.length);
      new Uint8Array(wasm.memory.buffer, at, bytes.length).set(bytes);
      return [at, bytes.length];
    };
    const [a, aLength] = handOver(new Uint8Array(numbers));
    const [b, bLength] = handOver(new TextEncoder().encode(namesText));
    if (!wasm.gx_load(a, aLength, b, bLength)) throw new Error("the graph could not be read");
    const ask = (request) => wasmModule.call(wasm, "graph\n" + request);

    // What a number stands for: the tables of the file of names, and the type of each page,
    // which the file of numbers gives after the places, the links and the communities.
    const tables = {};
    const lines = namesText.split("\n");
    for (let row = 1; row < lines.length && lines[row]; ) {
      const [name, count] = lines[row].split("\t");
      tables[name] = lines.slice(row + 1, row + 1 + Number(count)).map((line) => line.split("\t"));
      row += 1 + Number(count);
    }
    const slug = tables.nodes.map((row) => row[0]);
    const label = tables.nodes.map((row) => row[1]);
    const head = new DataView(numbers);
    const [n, m, c] = [8, 12, 16].map((at) => head.getUint32(at, true));
    const kind = new Uint8Array(numbers, 24 + 12 * n + 8 * m + 4 * c, n);
    const colourOf = (i) => "g-" + ((tables.kinds[kind[i]] || [])[2] || "hub");
    const address = (i) => prefix + (slug[i] ? "wiki/" + slug[i] + "/" : "");
    const shortName = [];
    const nameOf = (i) => shortName[i] || (shortName[i] = short(label[i]));

    // The buffers, read in place. The memory may grow whenever the module runs, so each look
    // at it takes it afresh.
    const view = (Type, which) => {
      const [at, words] = [wasm.gx_buffer(which), wasm.gx_length(which)];
      return new Type(wasm.memory.buffer, at, words * (Type === Uint8Array ? 4 : 1));
    };

    // ---- WebGL ----
    const compile = (vertex, fragment, width) => {
      const program = gl.createProgram();
      for (const [type, source] of [
        [gl.VERTEX_SHADER, vertex],
        [gl.FRAGMENT_SHADER, fragment],
      ]) {
        const shader = gl.createShader(type);
        gl.shaderSource(shader, common(width) + source);
        gl.compileShader(shader);
        if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(shader));
        gl.attachShader(program, shader);
      }
      gl.linkProgram(program);
      if (!gl.getProgramParameter(program, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(program));
      const uniform = {};
      for (let k = 0; k < gl.getProgramParameter(program, gl.ACTIVE_UNIFORMS); k += 1) {
        const name = gl.getActiveUniform(program, k).name;
        uniform[name] = gl.getUniformLocation(program, name);
      }
      return { program, uniform };
    };
    // A first frame gives the numbers of the view, among them the width of the texture. What it
    // changed is drawn with the next.
    wasm.gx_resize(frame.clientWidth || 1, frame.clientHeight || 1, 1);
    let pending = wasm.gx_frame(performance.now());
    const width = view(Float32Array, BUFFER.view)[12];
    const links = compile(LINK_VERTEX, LINK_FRAGMENT, width);
    const nodes = compile(NODE_VERTEX, NODE_FRAGMENT, width);

    const texture = gl.createTexture();
    gl.bindTexture(gl.TEXTURE_2D, texture);
    for (const [name, value] of [
      [gl.TEXTURE_MIN_FILTER, gl.NEAREST],
      [gl.TEXTURE_MAG_FILTER, gl.NEAREST],
      [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE],
      [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE],
    ])
      gl.texParameteri(gl.TEXTURE_2D, name, value);
    let rows = 0;
    const uploadPlaces = () => {
      const places = view(Float32Array, BUFFER.places);
      const height = places.length / 2 / width;
      gl.bindTexture(gl.TEXTURE_2D, texture);
      if (height !== rows) {
        rows = height;
        gl.texImage2D(gl.TEXTURE_2D, 0, gl.RG32F, width, rows, 0, gl.RG, gl.FLOAT, places);
      } else {
        // Only the rows that hold a place that changed.
        const [first, last] = view(Uint32Array, BUFFER.dirty);
        if (first < last) {
          const [top, bottom] = [Math.floor(first / width), Math.ceil(last / width)];
          gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, top, width, bottom - top, gl.RG, gl.FLOAT, places, top * width * 2);
        }
      }
      wasm.gx_copied();
    };

    // One array of instances for the links and one for the pages: those near the view, which
    // the module chooses. A link has its two ends and its look; a page has its look and which
    // page it is.
    // The four corners of the quad that each instance is drawn as.
    const corners = gl.createBuffer();
    gl.bindBuffer(gl.ARRAY_BUFFER, corners);
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([0, 0, 1, 0, 0, 1, 1, 1]), gl.STATIC_DRAW);
    const instances = (parts) => {
      const array = gl.createVertexArray();
      gl.bindVertexArray(array);
      gl.bindBuffer(gl.ARRAY_BUFFER, corners);
      gl.enableVertexAttribArray(3);
      gl.vertexAttribPointer(3, 2, gl.FLOAT, false, 0, 0);
      const buffers = parts.map(({ stride, attributes }) => {
        const buffer = gl.createBuffer();
        gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
        for (const [location, size, type, offset] of attributes) {
          gl.enableVertexAttribArray(location);
          if (type === gl.UNSIGNED_INT) gl.vertexAttribIPointer(location, size, type, stride, offset);
          else gl.vertexAttribPointer(location, size, type, type === gl.UNSIGNED_BYTE, stride, offset);
          gl.vertexAttribDivisor(location, 1);
        }
        return { buffer, size: 0 };
      });
      gl.bindVertexArray(null);
      return { array, buffers };
    };
    const linkArray = instances([
      { stride: 8, attributes: [[0, 2, gl.UNSIGNED_INT, 0]] },
      {
        stride: 8,
        attributes: [
          [1, 4, gl.UNSIGNED_BYTE, 0],
          [2, 1, gl.FLOAT, 4],
        ],
      },
    ]);
    const nodeArray = instances([
      {
        stride: 16,
        attributes: [
          [0, 4, gl.UNSIGNED_BYTE, 0],
          [1, 1, gl.FLOAT, 4],
          [2, 1, gl.FLOAT, 8],
          [4, 1, gl.UNSIGNED_INT, 12],
        ],
      },
    ]);
    const upload = (target, which) => {
      const data = view(Uint8Array, which);
      gl.bindBuffer(gl.ARRAY_BUFFER, target.buffer);
      if (data.length === target.size) gl.bufferSubData(gl.ARRAY_BUFFER, 0, data);
      else gl.bufferData(gl.ARRAY_BUFFER, data, gl.DYNAMIC_DRAW);
      target.size = data.length;
    };
    let [linkCount, nodeCount] = [0, 0];

    // ---- Colours, from the stylesheet ----
    let ink = [0, 0, 0];
    let paper = [1, 1, 1];
    let type = { ink: "#202122", muted: "#54595d", paper: "#ffffff", sans: "sans-serif" };
    const rgb = (colour) => {
      pen.fillStyle = "#888888";
      pen.fillStyle = colour || "#888888";
      const text = pen.fillStyle;
      if (text.startsWith("#")) return [1, 3, 5].map((k) => parseInt(text.slice(k, k + 2), 16));
      return (text.match(/[\d.]+/g) || [136, 136, 136]).slice(0, 3).map(Number);
    };
    const palette = () => {
      const root = getComputedStyle(document.documentElement);
      const probe = element("span");
      probe.hidden = true;
      frame.append(probe);
      for (const line of ask("palette").split("\n")) {
        const [slot, name] = line.split("\t");
        let value;
        if (name.startsWith("--")) value = root.getPropertyValue(name).trim();
        else {
          probe.className = name;
          value = getComputedStyle(probe).getPropertyValue("--c").trim();
        }
        const [r, g, b] = rgb(value);
        wasm.gx_colour(Number(slot), r | (g << 8) | (b << 16));
        if (slot === "0") paper = [r / 255, g / 255, b / 255];
        if (slot === "1") ink = [r / 255, g / 255, b / 255];
      }
      probe.remove();
      const value = (key, otherwise) => root.getPropertyValue(key).trim() || otherwise;
      type = { ink: value("--fg", type.ink), muted: value("--muted", type.muted), paper: value("--bg", type.paper), sans: value("--sans", type.sans) };
    };

    // ---- The names, which the module chose and placed ----
    const writeNames = (w, h, ratio) => {
      pen.setTransform(ratio, 0, 0, ratio, 0, 0);
      pen.clearRect(0, 0, w, h);
      const words = view(Uint32Array, BUFFER.labels);
      const places = new Float32Array(words.buffer, words.byteOffset, words.length);
      pen.textAlign = "left";
      pen.textBaseline = "alphabetic";
      pen.lineJoin = "round";
      pen.lineWidth = 3;
      pen.strokeStyle = type.paper;
      for (let k = 0; k + 4 < words.length; k += 5) {
        const [x, y, i, style, count] = [places[k], places[k + 1], words[k + 2], words[k + 3] & 255, words[k + 4]];
        pen.globalAlpha = ((words[k + 3] >> 8) & 255) / 255;
        if (style === STYLE.community) {
          // A community is named by its most central page, with the number of its pages.
          const name = nameOf(i);
          const more = " " + count;
          pen.font = "600 13px " + type.sans;
          const wide = pen.measureText(name).width;
          pen.font = "11px " + type.sans;
          const left = x - (wide + pen.measureText(more).width) / 2;
          pen.font = "600 13px " + type.sans;
          pen.fillStyle = type.ink;
          pen.strokeText(name, left, y);
          pen.fillText(name, left, y);
          pen.font = "11px " + type.sans;
          pen.fillStyle = type.muted;
          pen.strokeText(more, left + wide, y);
          pen.fillText(more, left + wide, y);
        } else {
          const name = nameOf(i);
          pen.font = (style === STYLE.strong ? "600 " : "") + "11px " + type.sans;
          pen.fillStyle = style === STYLE.faint ? type.muted : type.ink;
          const left = x - pen.measureText(name).width / 2;
          pen.strokeText(name, left, y);
          pen.fillText(name, left, y);
        }
      }
      pen.globalAlpha = 1;
    };

    // ---- A frame ----
    const draw = () => {
      const v = view(Float32Array, BUFFER.view);
      gl.viewport(0, 0, canvas.width, canvas.height);
      gl.clearColor(paper[0], paper[1], paper[2], 1);
      gl.clearDepth(1);
      gl.enable(gl.DEPTH_TEST);
      gl.depthFunc(gl.LESS);
      gl.enable(gl.BLEND);
      gl.blendFuncSeparate(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA, gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
      gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
      gl.activeTexture(gl.TEXTURE0);
      gl.bindTexture(gl.TEXTURE_2D, texture);
      for (const [{ program, uniform }, { array }, count] of [
        [links, linkArray, linkCount],
        [nodes, nodeArray, nodeCount],
      ]) {
        gl.useProgram(program);
        gl.uniform1i(uniform.u_places, 0);
        gl.uniform4f(uniform.u_camera, v[0], v[1], v[2], v[9]);
        gl.uniform4f(uniform.u_screen, v[3], v[4], v[10], v[11]);
        gl.uniform4f(uniform.u_layers, v[6], v[7], v[8], v[5]);
        if (uniform.u_ink) gl.uniform3f(uniform.u_ink, ink[0], ink[1], ink[2]);
        if (uniform.u_paper) gl.uniform3f(uniform.u_paper, paper[0], paper[1], paper[2]);
        gl.bindVertexArray(array);
        gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, 4, count);
      }
      gl.bindVertexArray(null);
      writeNames(v[3], v[4], v[5]);
    };

    // The link over the page that is pointed at: what the pointer is on, a link to open in a new
    // tab or to copy, and what the card of the page is shown for.
    let link = null;
    let linked = -1;
    const cover = () => {
      const i = wasm.gx_hover();
      if (i !== linked) {
        if (link) link.remove();
        link = null;
        linked = i;
        if (i >= 0) {
          link = element("a", "gx-at wikilink" + (i === wasm.gx_selected() ? " found" : ""));
          link.href = address(i);
          link.tabIndex = -1;
          link.draggable = false;
          link.setAttribute("aria-label", label[i]);
          frame.append(link);
        }
      }
      if (link) {
        const [x, y, w, h] = view(Float32Array, BUFFER.hover);
        Object.assign(link.style, { left: x + "px", top: y + "px", width: w + "px", height: h + "px" });
      }
    };

    let due = false;
    let first = true;
    const tick = (now) => {
      due = false;
      const changed = wasm.gx_frame(now) | pending;
      pending = 0;
      if (changed & CHANGED.places) uploadPlaces();
      if (changed & CHANGED.nodes) {
        upload(nodeArray.buffers[0], BUFFER.nodes);
        nodeCount = nodeArray.buffers[0].size / 16;
      }
      if (changed & CHANGED.links) {
        upload(linkArray.buffers[0], BUFFER.ends);
        upload(linkArray.buffers[1], BUFFER.links);
        linkCount = linkArray.buffers[1].size / 8;
      }
      draw();
      cover();
      if (changed & CHANGED.panel) describe();
      if (changed & CHANGED.address) {
        const state = ask("state");
        window.history.replaceState(null, "", window.location.pathname + (state ? "?" + state : ""));
      }
      if (first) {
        first = false;
        try {
          performance.measure("dlt graph: from the data to the first picture", { start: arrived });
        } catch {}
      }
      if (changed & CHANGED.more) again();
    };
    const again = () => {
      if (due) return;
      due = true;
      requestAnimationFrame(tick);
    };

    // ---- The panel of the page that is selected ----
    const panel = main.querySelector(".gx-panel");
    const said = main.querySelector("#gx-said");
    const entry = (i) => {
      const button = element("button", "gx-near");
      button.type = "button";
      button.dataset.i = i;
      button.append(element("span", "graph-key " + colourOf(i)), label[i]);
      return button;
    };
    const describe = () => {
      const s = wasm.gx_selected();
      if (link) link.classList.toggle("found", s >= 0 && s === linked);
      if (s < 0) {
        panel.hidden = true;
        panel.replaceChildren();
        if (said) said.textContent = "";
        return;
      }
      const close = element("button", "gx-close", "×");
      close.type = "button";
      close.setAttribute("aria-label", "Close");
      const card = element("div", "gx-card");
      card.append(element("div", "card-title", label[s]));
      const open = element("a", "gx-open", "Open this page");
      open.href = address(s);
      const where = cards.addressOf(open);
      if (where)
        cards.load(where).then((html) => {
          if (wasm.gx_selected() === s && html) cards.fill(card, html);
        });
      const parts = [close, card, open];
      // The path from this page to another, with the relation of each step.
      const choosing = wasm.gx_choosing();
      const path = ask("path");
      const route = element("div", "gx-route");
      const start = element("button", "gx-route-start", choosing ? "Click the page to go to, or find it" : path ? "A path to another page" : "Find a path to another page");
      start.type = "button";
      start.setAttribute("aria-pressed", choosing ? "true" : "false");
      route.append(start);
      if (path.startsWith("none\t")) {
        route.append(element("p", "gx-route-none", "No path over the links shown leads to " + label[Number(path.split("\t")[1])] + "."));
      } else if (path) {
        const steps = element("ol", "gx-route-steps");
        path.split("\n").forEach((line, k) => {
          const [words, i] = line.split("\t");
          const item = element("li");
          if (k) item.append(element("span", "gx-route-how", words));
          item.append(entry(Number(i)));
          steps.append(item);
        });
        route.append(steps);
      }
      parts.push(route);
      // The pages linked with it, under the relation that links them.
      let count = 0;
      for (const line of ask("links").split("\n")) {
        if (!line) continue;
        const [heading, list] = line.split("\t");
        const pages = list.split(" ").map(Number);
        count += pages.length;
        parts.push(element("h2", "", heading + " (" + pages.length + ")"));
        const items = element("ul", "gx-links-list");
        pages.forEach((i) => {
          const item = element("li");
          item.append(entry(i));
          items.append(item);
        });
        parts.push(items);
      }
      panel.replaceChildren(...parts);
      panel.hidden = false;
      panel.scrollTop = 0;
      if (said) said.textContent = label[s] + ", linked with " + count + (count === 1 ? " page." : " pages.");
    };
    panel.addEventListener("click", (event) => {
      if (event.target.closest(".gx-close")) wasm.gx_select(-1, 0);
      else if (event.target.closest(".gx-route-start")) wasm.gx_choose_target(wasm.gx_choosing() ? 0 : 1);
      else {
        const button = event.target.closest(".gx-near");
        if (!button) return;
        const i = Number(button.dataset.i);
        if (wasm.gx_choosing()) wasm.gx_target(i);
        else wasm.gx_select(i, 1);
      }
      again();
    });
    // A page of the panel that is pointed at stands out in the graph.
    const pointAt = (event) => {
      const on = event.type === "pointerout" ? event.relatedTarget : event.target;
      const button = on instanceof Element ? on.closest(".gx-near") : null;
      wasm.gx_point(button ? Number(button.dataset.i) : -1);
      again();
    };
    for (const list of [panel, main.querySelector("#gx-results")]) {
      list.addEventListener("pointerover", pointAt);
      list.addEventListener("focusin", pointAt);
      list.addEventListener("pointerout", pointAt);
    }

    // ---- The pointer ----
    const hint = main.querySelector(".gx-hint");
    const point = (event) => {
      const box = canvas.getBoundingClientRect();
      return [event.clientX - box.left, event.clientY - box.top];
    };
    const flags = (event) => (event.pointerType === "touch" ? 1 : 0) | (event.metaKey || event.ctrlKey || event.shiftKey ? 2 : 0);
    let pressed = null;
    let dragged = false;
    const go = (act) => {
      if (act === OPEN && wasm.gx_selected() >= 0) window.location.href = address(wasm.gx_selected());
    };
    frame.addEventListener("pointerdown", (event) => {
      if (event.button !== 0) return;
      if (hint) hint.hidden = true;
      wasm.gx_pointer(0, event.pointerId, ...point(event), flags(event));
      pressed = { id: event.pointerId, x: event.clientX, y: event.clientY, moved: false };
      dragged = false;
      again();
    });
    frame.addEventListener("pointermove", (event) => {
      wasm.gx_pointer(1, event.pointerId, ...point(event), flags(event));
      if (pressed && pressed.id === event.pointerId && !pressed.moved && Math.hypot(event.clientX - pressed.x, event.clientY - pressed.y) >= 4) {
        // From here on the pointer belongs to the graph, also when it leaves the picture.
        pressed.moved = true;
        frame.setPointerCapture(event.pointerId);
        frame.classList.add("moving");
      }
      again();
    });
    const lift = (cancel) => (event) => {
      const act = wasm.gx_pointer(cancel ? 3 : 2, event.pointerId, ...point(event), flags(event));
      if (pressed && pressed.id === event.pointerId) {
        dragged = pressed.moved;
        pressed = null;
        frame.classList.remove("moving");
      }
      go(act);
      again();
    };
    frame.addEventListener("pointerup", lift(false));
    frame.addEventListener("pointercancel", lift(true));
    frame.addEventListener("pointerleave", (event) => {
      if (pressed) return;
      wasm.gx_pointer(4, event.pointerId, ...point(event), flags(event));
      again();
    });
    // The browser would drag the link of the page away as a link.
    frame.addEventListener("dragstart", (event) => event.preventDefault());
    // A click with a key that opens a link elsewhere is the browser's; any other the graph has
    // already answered.
    frame.addEventListener(
      "click",
      (event) => {
        if (event.target === link && !dragged && (event.metaKey || event.ctrlKey || event.shiftKey)) return;
        event.preventDefault();
      },
      true,
    );
    frame.addEventListener(
      "wheel",
      (event) => {
        event.preventDefault();
        if (hint) hint.hidden = true;
        // A wheel turns in lines or pages on some systems; a pinch on a trackpad arrives as a
        // wheel with the Ctrl key and small steps.
        const turn = event.deltaY * (event.deltaMode === 1 ? 16 : event.deltaMode === 2 ? 400 : 1);
        wasm.gx_wheel(...point(event), turn, event.ctrlKey ? 1 : 0);
        again();
      },
      { passive: false },
    );

    // ---- Finding a page ----
    const tools = main.querySelector(".gx-tools");
    const search = main.querySelector("#gx-find");
    const results = main.querySelector("#gx-results");
    let found = [];
    let active = 0;
    const mark = () => [...results.children].forEach((item, k) => item.classList.toggle("active", k === active));
    const find = () => {
      const query = search.value.trim();
      found = [];
      active = 0;
      if (!query) {
        results.hidden = true;
        return;
      }
      found = ask("find\n" + query.replace(/\s+/g, " "))
        .split(" ")
        .filter(Boolean)
        .map(Number);
      results.replaceChildren(
        ...found.map((i) => {
          const item = element("li");
          item.append(entry(i));
          return item;
        }),
      );
      if (!found.length) results.append(element("li", "empty", "No page with that name"));
      results.hidden = false;
      mark();
    };
    // The search of the site finds pages by more than their names. Its index is fetched when the
    // reader first turns to the box, and the list is made again once it is there.
    search.addEventListener("focus", () => searchIndex().then(find, () => {}), { once: true });
    const choose = (i) => {
      results.hidden = true;
      search.value = "";
      found = [];
      if (wasm.gx_choosing()) wasm.gx_target(i);
      else wasm.gx_select(i, 1);
      again();
    };
    tools.addEventListener("submit", (event) => event.preventDefault());
    search.addEventListener("input", find);
    search.addEventListener("focus", find);
    search.addEventListener("keydown", (event) => {
      if (event.key === "Escape") {
        search.value = "";
        find();
        search.blur();
      } else if (found.length && (event.key === "ArrowDown" || event.key === "ArrowUp")) {
        event.preventDefault();
        active = (active + (event.key === "ArrowDown" ? 1 : -1) + found.length) % found.length;
        mark();
      } else if (event.key === "Enter" && found.length) {
        event.preventDefault();
        choose(found[active]);
      }
    });
    results.addEventListener("click", (event) => {
      const button = event.target.closest(".gx-near");
      if (button) choose(Number(button.dataset.i));
    });
    document.addEventListener("click", (event) => {
      if (!event.target.closest(".gx-search")) results.hidden = true;
    });

    // ---- What is shown: the lens, the steps around the selected page, the types and the links ----
    const lens = tools.querySelector("select[name=lens]");
    const depth = tools.querySelector("select[name=depth]");
    lens.addEventListener("change", () => {
      wasm.gx_lens(Number(lens.value));
      again();
    });
    depth.addEventListener("change", () => {
      wasm.gx_depth(Number(depth.value));
      again();
    });
    tools.querySelectorAll("input[type=checkbox]").forEach((box) =>
      box.addEventListener("change", () => {
        if (box.name === "kind") wasm.gx_show_kind(Number(box.value), box.checked ? 1 : 0);
        else wasm.gx_show_group(Number(box.value), box.checked ? 1 : 0);
        if (!results.hidden) find();
        again();
      }),
    );
    // The controls say what the address asked for.
    const showState = () => {
      const state = new URLSearchParams(ask("state"));
      const chosen = [...lens.options].find((option) => option.dataset.key === (state.get("lens") || ""));
      if (chosen) lens.value = chosen.value;
      depth.value = state.get("depth") || "1";
      const hidden = { kind: (state.get("hide") || "").split(","), group: (state.get("without") || "").split(",") };
      const keys = { kind: tables.kinds.map((row) => row[0]), group: tables.groups.map((row) => row[0]) };
      tools.querySelectorAll("input[type=checkbox]").forEach((box) => (box.checked = !hidden[box.name].includes(keys[box.name][Number(box.value)])));
    };

    const buttons = main.querySelector(".gx-zoom");
    buttons.addEventListener("click", (event) => {
      const button = event.target.closest("[data-zoom]");
      if (!button) return;
      if (button.dataset.zoom === "fit") wasm.gx_fly_home();
      else wasm.gx_key(KEY[button.dataset.zoom === "in" ? "+" : "-"], 0);
      again();
    });

    // ---- The keyboard: the arrows walk from the selected page to a linked one, or move the
    // view; + and - zoom, 0 shows everything, Enter opens the selected page, Escape lets go, and
    // / goes to the search. ----
    document.addEventListener("keydown", (event) => {
      if (event.metaKey || event.ctrlKey || event.altKey) return;
      const there = event.target instanceof Element ? event.target : null;
      if (there && there.closest("input, select, textarea, .gx-panel, .gx-tools")) return;
      if (event.key === "/") {
        event.preventDefault();
        return search.focus();
      }
      const key = KEY[event.key];
      if (!key || (event.key === "Enter" && there && there.closest("a, button"))) return;
      const act = wasm.gx_key(key, event.shiftKey ? 1 : 0);
      if (!act) return;
      event.preventDefault();
      go(act);
      again();
    });

    // ---- The size of the picture, and the colours of the scheme ----
    const measure = () => {
      const [w, h] = [frame.clientWidth || 1, frame.clientHeight || 1];
      const ratio = Math.min(window.devicePixelRatio || 1, 3);
      for (const surface of [canvas, overlay]) {
        surface.width = Math.round(w * ratio);
        surface.height = Math.round(h * ratio);
      }
      wasm.gx_resize(w, h, ratio);
      // A new size empties the picture, so it is drawn again at once.
      tick(performance.now());
    };
    palette();
    window.matchMedia("(prefers-color-scheme: dark)").addEventListener("change", () => {
      palette();
      again();
    });
    // An address keeps what was selected and shown.
    if (window.location.search) ask("restore\n" + window.location.search);
    showState();
    tools.hidden = false;
    buttons.hidden = false;
    if (hint) hint.hidden = false;
    new ResizeObserver(measure).observe(frame);
    measure();
    // The names are measured in the site's type, which may arrive after the first drawing.
    if (document.fonts && document.fonts.ready) document.fonts.ready.then(again);
  };
})();
