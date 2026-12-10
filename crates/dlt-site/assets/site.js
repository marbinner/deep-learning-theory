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
  let waiting = null; // in the graph: the element whose card is shown once the pointer rests
  let closed = null; // the element whose card the reader closed while pointing at it
  let focused = null; // the link whose card is shown because the link has the focus
  let showTimer = 0;
  let hideTimer = 0;

  // What has a card: a symbol, and a link to a page of the wiki, wherever the link stands.
  const SOURCES = "[data-sym], a[href]";
  const target = (node) => {
    if (!(node instanceof Element) || node.closest(".card-pop")) return null;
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

  const unwait = () => {
    clearTimeout(showTimer);
    waiting = null;
  };
  const stay = () => {
    clearTimeout(hideTimer);
    hideTimer = 0;
  };

  const hide = () => {
    unwait();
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
    unwait();
    if (!hideTimer && (anchor || !pop.hidden)) hideTimer = setTimeout(hide, ms);
  };

  const show = (el, x) => {
    unwait();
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
    if (el === anchor || el === waiting || el === closed) return;
    unwait();
    const x = event.clientX;
    // A card appears at once. In the graph of all pages the pointer crosses many pages on
    // its way, so there a card waits until the pointer has been on a page for a moment.
    if (!el.closest(".gx-frame")) return show(el, x);
    cards.load(cards.addressOf(el));
    waiting = el;
    showTimer = setTimeout(() => show(el, x), 250);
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
        words.every((word) => entry.dataset.text.includes(word));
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

// Search. The engine is the tool's own, compiled to WebAssembly, so that the site finds what
// `dlt search` finds. It is handed the index of the site once, when the reader first turns to
// a search box, and answers each search with the list to show, as HTML.
(() => {
  const prefix = document.body.dataset.prefix || "";
  const stamp = document.body.dataset.stamp || "";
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
    (engine = fetch(prefix + "search-index.txt?v=" + stamp)
      .then((response) => (response.ok ? response.text() : Promise.reject(new Error("no index"))))
      .then((index) =>
        wasmModule
          .load()
          .then((wasm) => {
            wasmModule.call(wasm, "search\nload\n" + index);
            return (request) => wasmModule.call(wasm, "search\nfind\n" + request);
          })
          .catch(() => plain(index)),
      )
      .catch((error) => {
        // An index that did not arrive is asked for again the next time.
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
    document.addEventListener("click", (event) => {
      if (!input.form.contains(event.target)) close();
    });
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

// The graph of all pages, over the whole window. The site's build lays it out and gives it to
// the page as data; here it is drawn on a canvas, so that thousands of pages and links cost
// one drawing for each frame and not an element each. It can be moved, zoomed, searched and
// narrowed. A page that is clicked is selected: its links stand out and a panel lists the
// pages it is linked with, so that the reader can walk from page to page. A page that is
// dragged pulls its neighbours along, by the same simulation that laid the graph out.
(() => {
  const canvas = document.querySelector("canvas.gx");
  const source = document.getElementById("gx-data");
  if (!canvas || !source || !canvas.getContext) return;
  let data;
  try {
    data = JSON.parse(source.textContent);
  } catch {
    return;
  }
  const frame = canvas.parentElement;
  const main = canvas.closest(".gx-main") || document.body;
  const pen = canvas.getContext("2d");
  const count = data.nodes.length;
  const at = data.nodes.map((node) => [node[0], node[1]]);
  const family = data.nodes.map((node) => data.families[node[2]]);
  const label = data.nodes.map((node) => node[3]);
  const address = data.nodes.map((node) => node[4]);
  const field = (name) => {
    const k = data.fields.indexOf(name);
    return data.nodes.map((node) => (k < 0 ? "" : node[5 + k]));
  };
  const topics = field("topic").map((text) => text.split(" "));
  const review = field("review");
  const ends = [];
  for (let k = 0; k + 1 < data.links.length; k += 2) ends.push([data.links[k], data.links[k + 1]]);
  // For each page, the pages it is linked with and the lines that say so.
  const near = at.map(() => []);
  const edges = at.map(() => []);
  ends.forEach(([a, b], k) => {
    near[a].push(b);
    near[b].push(a);
    edges[a].push(k);
    edges[b].push(k);
  });
  const lower = label.map((text) => text.toLowerCase());
  // A page is a dot, larger the more links it has, with the start of its name under it.
  const radius = near.map((list) => 4 + 1.6 * Math.sqrt(list.length));
  const name = label.map((text) => {
    const letters = Array.from(text);
    return letters.length <= 30 ? text : letters.slice(0, 29).join("").trimEnd() + "…";
  });
  // What the reader has left out: families of pages, and the pages outside a topic or a
  // state of review.
  const hidden = new Set();
  const off = at.map(() => false);
  const gone = (i) => off[i] || hidden.has(family[i]);

  // Colours and type are the stylesheet's, for the light scheme and the dark one.
  const probe = document.createElement("span");
  probe.hidden = true;
  frame.append(probe);
  let ink = { family: {}, faint: {} };
  // A colour between two of the stylesheet's: the share of the first, on the second. What
  // does not stand out is drawn in such a colour and not through a veil, which would have
  // the browser work out where thousands of lines cross.
  const blend = (first, second, share) => {
    const parts = (colour) => {
      pen.fillStyle = "#000000";
      pen.fillStyle = colour;
      const hex = pen.fillStyle;
      return /^#[0-9a-f]{6}$/i.test(hex) ? [1, 3, 5].map((k) => parseInt(hex.slice(k, k + 2), 16)) : null;
    };
    const [a, b] = [parts(first), parts(second)];
    if (!a || !b) return first;
    return "rgb(" + a.map((value, k) => Math.round(value * share + b[k] * (1 - share))).join(",") + ")";
  };
  const dip = () => {
    const root = getComputedStyle(document.documentElement);
    const value = (key, otherwise) => root.getPropertyValue(key).trim() || otherwise;
    ink = {
      fg: value("--fg", "#202122"),
      bg: value("--bg", "#ffffff"),
      line: value("--border", "#c8ccd1"),
      lit: value("--muted", "#54595d"),
      font: "11px " + value("--sans", "sans-serif"),
      family: {},
      faint: {},
    };
    ink.faintLine = blend(ink.line, ink.bg, 0.25);
    ink.faintName = blend(ink.fg, ink.bg, 0.2);
    data.families.forEach((key) => {
      probe.className = "g-" + key;
      ink.family[key] = getComputedStyle(probe).getPropertyValue("--c").trim() || ink.lit;
      ink.faint[key] = blend(ink.family[key], ink.bg, 0.2);
    });
    pen.font = ink.font;
  };
  // The width of each name on the screen, measured when it is first needed.
  const wide = new Float32Array(count);
  const width = (i) => {
    if (!wide[i]) {
      pen.font = ink.font;
      wide[i] = pen.measureText(name[i]).width || 1;
    }
    return wide[i];
  };

  // The part of the plane that is shown. The picture keeps its proportions, so one scale
  // holds for both directions: `unit` is the width of a pixel in the coordinates of the graph.
  const whole = { x: data.box[0], y: data.box[1], w: data.box[2], h: data.box[3] };
  let view = { ...whole };
  let size = [canvas.clientWidth || 1, canvas.clientHeight || 1];
  let dense = 1; // how many dots of the screen a pixel has
  const unit = () => Math.max(view.w / size[0], view.h / size[1]) || 1;
  // Where a point of the graph is in the picture, in pixels from its corner.
  const across = (x, scale) => (x - view.x - view.w / 2) / scale + size[0] / 2;
  const down = (y, scale) => (y - view.y - view.h / 2) / scale + size[1] / 2;

  // The page under the pointer, and the page that is selected.
  let hover = null;
  let selected = null;

  // Names must not lie over each other. Going from the page with the most links down, a page
  // shows its name if there is room for it; another shows its name when it is pointed at.
  // Only the pages in view are looked at, and what is in the way is found through a grid, so
  // that the work grows with the number of pages in view and not with its square.
  const order = at.map((_, i) => i).sort((a, b) => near[b].length - near[a].length || a - b);
  const quiet = new Uint8Array(count);
  const names = () => {
    const scale = unit();
    const cell = 96 * scale;
    const [cx, cy] = [view.x + view.w / 2, view.y + view.h / 2];
    const [rx, ry] = [(size[0] / 2 + 240) * scale, (size[1] / 2 + 60) * scale];
    const grid = new Map();
    const boxes = [];
    const cells = (box, each) => {
      for (let gx = Math.floor(box[0] / cell); gx <= Math.floor((box[0] + box[2]) / cell); gx += 1) {
        for (let gy = Math.floor(box[1] / cell); gy <= Math.floor((box[1] + box[3]) / cell); gy += 1) {
          if (each(gx * 65537 + gy)) return true;
        }
      }
      return false;
    };
    const keep = (box) => {
      const index = boxes.push(box) - 1;
      cells(box, (key) => {
        const list = grid.get(key);
        if (list) list.push(index);
        else grid.set(key, [index]);
      });
    };
    const clash = (box) =>
      cells(box, (key) =>
        (grid.get(key) || []).some((index) => {
          const k = boxes[index];
          return box[0] < k[0] + k[2] && k[0] < box[0] + box[2] && box[1] < k[1] + k[3] && k[1] < box[1] + box[3];
        }),
      );
    const seen = (i) => !gone(i) && Math.abs(at[i][0] - cx) < rx && Math.abs(at[i][1] - cy) < ry;
    // The page that stands out is named first, then the page that is selected and the pages
    // linked with the one that stands out, then the rest.
    const focus = hover !== null ? hover : selected;
    const first = new Set(focus === null ? [] : [focus, ...(selected === null ? [] : [selected]), ...near[focus]]);
    const shown = [...first].filter(seen).concat(order.filter((i) => !first.has(i) && seen(i)));
    // What is in the way: first every dot.
    for (const i of shown) {
      const r = radius[i] * scale;
      keep([at[i][0] - r, at[i][1] - r, 2 * r, 2 * r]);
    }
    for (const i of shown) {
      const [w, h] = [width(i) * scale, 13 * scale];
      const box = [at[i][0] - w / 2, at[i][1] + (radius[i] + 2) * scale, w, h];
      const hide = clash(box);
      if (!hide) keep(box);
      quiet[i] = hide ? 1 : 0;
    }
  };

  // What stands out: the page under the pointer and the pages it is linked with, and
  // otherwise those of the page that is selected.
  const bright = new Uint8Array(count);
  const marked = new Uint8Array(ends.length);
  let dim = false;

  // The link over the page that is pointed at. It is what the pointer is on: a link to open
  // in a new tab or to copy, and what the card of the page is shown for.
  let link = null;
  const cover = (scale = unit()) => {
    if (!link || hover === null) return;
    const i = hover;
    const half = Math.max(radius[i] + 3, width(i) / 2 + 2);
    link.style.left = across(at[i][0], scale) - half + "px";
    link.style.top = down(at[i][1], scale) - radius[i] - 3 + "px";
    link.style.width = 2 * half + "px";
    link.style.height = 2 * radius[i] + 20 + "px";
  };

  // The picture. Everything is drawn again for each frame: the lines in one stroke, the dots
  // of each family in one, and the names that have room.
  const sx = new Float32Array(count);
  const sy = new Float32Array(count);
  const draw = (rename = true) => {
    due = false;
    if (rename) names();
    const scale = unit();
    const [w, h] = size;
    pen.setTransform(dense, 0, 0, dense, 0, 0);
    pen.clearRect(0, 0, w, h);
    const there = new Uint8Array(count); // 1: shown; 2: shown and inside the picture
    for (let i = 0; i < count; i += 1) {
      if (gone(i)) continue;
      sx[i] = across(at[i][0], scale);
      sy[i] = down(at[i][1], scale);
      there[i] = sx[i] > -160 && sx[i] < w + 160 && sy[i] > -40 && sy[i] < h + 40 ? 2 : 1;
    }
    // The links. One that has both ends beyond the same edge of the picture is not in it.
    const lines = (wanted) => {
      pen.beginPath();
      for (let k = 0; k < ends.length; k += 1) {
        const [a, b] = ends[k];
        if (!there[a] || !there[b] || (dim && marked[k] !== wanted)) continue;
        if (there[a] === 1 && there[b] === 1) {
          if ((sx[a] < 0 && sx[b] < 0) || (sx[a] > w && sx[b] > w) || (sy[a] < 0 && sy[b] < 0) || (sy[a] > h && sy[b] > h)) continue;
        }
        pen.moveTo(sx[a], sy[a]);
        pen.lineTo(sx[b], sy[b]);
      }
      pen.stroke();
    };
    pen.lineWidth = 1;
    pen.strokeStyle = dim ? ink.faintLine : ink.line;
    lines(0);
    if (dim) {
      pen.strokeStyle = ink.lit;
      lines(1);
    }
    // The pages: those that do not stand out first and faint, then the others.
    pen.textAlign = "center";
    pen.textBaseline = "alphabetic";
    pen.lineJoin = "round";
    pen.font = ink.font;
    for (const wanted of dim ? [0, 1] : [0]) {
      const faint = dim && !wanted;
      for (const key of data.families) {
        if (hidden.has(key)) continue;
        pen.beginPath();
        for (let i = 0; i < count; i += 1) {
          if (there[i] !== 2 || family[i] !== key || (dim && bright[i] !== wanted)) continue;
          pen.moveTo(sx[i] + radius[i], sy[i]);
          pen.arc(sx[i], sy[i], radius[i], 0, 2 * Math.PI);
        }
        pen.fillStyle = faint ? ink.faint[key] : ink.family[key];
        pen.fill();
        pen.lineWidth = 2;
        pen.strokeStyle = ink.bg;
        pen.stroke();
      }
      // The page that is selected and the page that is pointed at have a ring.
      for (const [i, thick] of [
        [selected, 3],
        [hover, 2],
      ]) {
        if (i === null || there[i] !== 2 || (dim && bright[i] !== wanted) || (thick === 2 && i === selected)) continue;
        pen.beginPath();
        pen.arc(sx[i], sy[i], radius[i], 0, 2 * Math.PI);
        pen.lineWidth = thick;
        pen.strokeStyle = faint ? ink.faintName : ink.fg;
        pen.stroke();
      }
      pen.lineWidth = 3;
      pen.strokeStyle = ink.bg;
      pen.fillStyle = faint ? ink.faintName : ink.fg;
      for (let i = 0; i < count; i += 1) {
        if (there[i] !== 2 || (quiet[i] && i !== hover) || (dim && bright[i] !== wanted)) continue;
        const y = sy[i] + radius[i] + 12;
        pen.strokeText(name[i], sx[i], y);
        pen.fillText(name[i], sx[i], y);
      }
    }
    cover(scale);
  };
  // Every change is drawn once, with the next frame.
  let due = false;
  const show = () => {
    if (due) return;
    due = true;
    requestAnimationFrame(() => draw());
  };

  // A point of the window in the coordinates of the graph.
  const point = (event) => {
    const box = canvas.getBoundingClientRect();
    const scale = unit();
    return [
      view.x + view.w / 2 + (event.clientX - box.left - box.width / 2) * scale,
      view.y + view.h / 2 + (event.clientY - box.top - box.height / 2) * scale,
      scale,
    ];
  };
  // The page at a point of the window: the one whose dot is nearest, and otherwise the one
  // whose name is there.
  const hit = (event) => {
    const box = canvas.getBoundingClientRect();
    const scale = unit();
    const [px, py] = [event.clientX - box.left, event.clientY - box.top];
    let [best, least] = [null, Infinity];
    for (let i = 0; i < count; i += 1) {
      if (gone(i)) continue;
      const [dx, dy] = [px - across(at[i][0], scale), py - down(at[i][1], scale)];
      const reach = radius[i] + 3;
      let far = dx * dx + dy * dy;
      if (far > reach * reach) {
        const named = (!quiet[i] || i === hover) && dy > 0 && dy < radius[i] + 17 && Math.abs(dx) < width(i) / 2 + 2;
        if (!named) continue;
        far += 1e6; // a dot comes before a name
      }
      if (far < least) [best, least] = [i, far];
    }
    return best;
  };
  // The closest view shows about three hundred units of the graph, a handful of pages.
  const zoom = (factor, x = view.x + view.w / 2, y = view.y + view.h / 2) => {
    const w = Math.min(whole.w * 4, Math.max(Math.min(whole.w, 300), view.w * factor));
    const ratio = w / view.w;
    view = { x: x - (x - view.x) * ratio, y: y - (y - view.y) * ratio, w, h: view.h * ratio };
    show();
  };
  const centre = (i) => {
    view = { ...view, x: at[i][0] - view.w / 2, y: at[i][1] - view.h / 2 };
    show();
  };
  const inView = (i) => {
    const scale = unit();
    const [dx, dy] = [at[i][0] - view.x - view.w / 2, at[i][1] - view.y - view.h / 2];
    return Math.abs(dx) < (size[0] / 2 - 60) * scale && Math.abs(dy) < (size[1] / 2 - 60) * scale;
  };

  const light = () => {
    const i = hover !== null ? hover : selected;
    bright.fill(0);
    marked.fill(0);
    dim = i !== null;
    if (dim) {
      bright[i] = 1;
      near[i].forEach((k) => (bright[k] = 1));
      edges[i].forEach((k) => (marked[k] = 1));
    }
    show();
  };
  // `under` says that the pointer is on the page: then the page gets its link.
  const point_at = (i, under = false) => {
    if (i === hover && (!under || link)) return;
    hover = i;
    if (link) link.remove();
    link = null;
    if (i !== null && under) {
      link = document.createElement("a");
      link.className = "gx-at wikilink" + (i === selected ? " found" : "");
      link.href = address[i];
      link.tabIndex = -1;
      link.draggable = false;
      link.setAttribute("aria-label", label[i]);
      cover();
      frame.append(link);
    }
    light();
  };

  // The page that is selected, and the panel that says what it is and lists its links.
  const panel = main.querySelector(".gx-panel");
  const slug = (i) => (address[i].match(/(?:^|\/)wiki\/([^\/#]+)\/$/) || [])[1];
  const element = (tag, className, text) => {
    const made = document.createElement(tag);
    if (className) made.className = className;
    if (text !== undefined) made.textContent = text;
    return made;
  };
  const entry = (i) => {
    const button = element("button", "gx-near");
    button.type = "button";
    button.dataset.i = i;
    button.append(element("span", "graph-key g-" + family[i]), label[i]);
    return button;
  };
  const describe = (i) => {
    if (!panel) return;
    const close = element("button", "gx-close", "×");
    close.type = "button";
    close.setAttribute("aria-label", "Close");
    const card = element("div", "gx-card");
    card.append(element("div", "card-title", label[i]));
    const open = element("a", "gx-open", "Open this page");
    open.href = address[i];
    const card_at = cards.addressOf(open);
    if (card_at)
      cards.load(card_at).then((html) => {
        if (selected === i && html) cards.fill(card, html);
      });
    const linked = near[i].filter((k) => !gone(k)).sort((a, b) => lower[a].localeCompare(lower[b]));
    const heading = element("h2", "", linked.length === 1 ? "Linked with 1 page" : "Linked with " + linked.length + " pages");
    const list = element("ul", "gx-links-list");
    linked.forEach((k) => {
      const item = element("li");
      item.append(entry(k));
      list.append(item);
    });
    panel.replaceChildren(close, card, open, heading, list);
    panel.hidden = false;
    panel.scrollTop = 0;
  };
  const select = (i, bring = true) => {
    selected = i;
    if (link) link.classList.toggle("found", i !== null && i === hover);
    const query = i !== null && slug(i) ? "?at=" + slug(i) : "";
    window.history.replaceState(null, "", window.location.pathname + query);
    if (i === null) {
      if (panel) panel.hidden = true;
      return light();
    }
    describe(i);
    if (bring && !inView(i)) centre(i);
    light();
  };
  // A click on a page selects it; a click on the page that is selected opens it.
  const pick = (i) => {
    if (i === selected) window.location.href = address[i];
    else select(i);
  };
  if (panel) {
    panel.addEventListener("click", (event) => {
      if (event.target.closest(".gx-close")) return select(null);
      const button = event.target.closest(".gx-near");
      if (button) select(+button.dataset.i);
    });
    panel.addEventListener("pointerover", (event) => {
      const button = event.target.closest(".gx-near");
      if (button) point_at(+button.dataset.i);
    });
    panel.addEventListener("focusin", (event) => {
      const button = event.target.closest(".gx-near");
      if (button) point_at(+button.dataset.i);
    });
    panel.addEventListener("pointerout", () => point_at(null));
  }

  // Dragging. The background moves the view. A page moves itself, and with the module loaded
  // the simulation moves the others; a drag is not a click, so it selects nothing.
  const large = count > 600;
  let wasm = null;
  let started = false;
  let running = false;
  const ask = (request) => {
    try {
      return wasmModule.call(wasm, "graph\n" + request);
    } catch {
      wasm = null;
      return null;
    }
  };
  const run = () => {
    if (running || !wasm) return;
    running = true;
    let frames = 0;
    const step = () => {
      const answer = wasm && ask(large ? "step\n1" : "step\n2");
      if (!answer) return (running = false);
      const [state, places] = answer.split("\n");
      const going = state === "move" || !!drag;
      places.split(" ").forEach((text, i) => {
        const comma = text.indexOf(",");
        at[i] = [+text.slice(0, comma), +text.slice(comma + 1)];
      });
      frames += 1;
      // Which names have room is decided a few times a second while the pages move.
      draw(!going || frames % 6 === 0);
      if (going) requestAnimationFrame(step);
      else running = false;
    };
    requestAnimationFrame(step);
  };
  const begin = () => {
    if (started) return;
    started = true;
    wasmModule
      .load()
      .then((exports) => {
        wasm = exports;
        ask("start\n" + at.map((p) => p.join(",")).join(" ") + "\n" + ends.map((pair) => pair.join("-")).join(" "));
        if (drag && drag.node !== null) ask("hold\n" + drag.node + " " + at[drag.node].join(" "));
        run();
      })
      .catch(() => {});
  };

  let drag = null;
  let dragged = false;
  const fingers = new Map(); // the pointers that are down: two of them zoom
  const spread = () => {
    const [a, b] = [...fingers.values()];
    return [Math.hypot(a[0] - b[0], a[1] - b[1]), { clientX: (a[0] + b[0]) / 2, clientY: (a[1] + b[1]) / 2 }];
  };
  const drop = () => {
    if (!drag) return;
    if (drag.node !== null && wasm) ask("release\n" + drag.node);
    dragged = drag.moved;
    drag = null;
    frame.classList.remove("moving");
    run();
  };
  const hint = main.querySelector(".gx-hint");
  frame.addEventListener("pointerdown", (event) => {
    if (event.button !== 0) return;
    if (hint) hint.hidden = true;
    fingers.set(event.pointerId, [event.clientX, event.clientY]);
    if (fingers.size > 1) return drop();
    drag = { node: hit(event), last: [event.clientX, event.clientY], travel: 0, moved: false };
    dragged = false;
  });
  frame.addEventListener("pointermove", (event) => {
    if (!fingers.has(event.pointerId)) {
      // The pointer is over the graph with no button down: the page under it stands out.
      if (event.pointerType !== "touch" && !event.buttons && !drag) point_at(hit(event), true);
      return;
    }
    const before = fingers.size === 2 ? spread()[0] : 0;
    fingers.set(event.pointerId, [event.clientX, event.clientY]);
    if (fingers.size === 2) {
      const [after, middle] = spread();
      const [x, y] = point(middle);
      if (before > 0 && after > 0) zoom(before / after, x, y);
      return;
    }
    if (!drag) return;
    const [dx, dy] = [event.clientX - drag.last[0], event.clientY - drag.last[1]];
    drag.last = [event.clientX, event.clientY];
    drag.travel += Math.hypot(dx, dy);
    if (drag.travel < 4) return;
    if (!drag.moved) {
      // From here on the pointer belongs to the graph, also when it leaves the picture.
      drag.moved = true;
      frame.setPointerCapture(event.pointerId);
      frame.classList.add("moving");
    }
    const [x, y, scale] = point(event);
    if (drag.node === null) {
      view.x -= dx * scale;
      view.y -= dy * scale;
      show();
      return;
    }
    begin();
    at[drag.node] = [x, y];
    if (wasm) {
      ask("hold\n" + drag.node + " " + x + " " + y);
      run();
    } else {
      show();
    }
  });
  const lift = (event) => {
    fingers.delete(event.pointerId);
    drop();
  };
  frame.addEventListener("pointerup", lift);
  frame.addEventListener("pointercancel", lift);
  frame.addEventListener("pointerleave", (event) => {
    if (!drag && event.pointerType !== "touch") point_at(null);
  });
  // The browser would drag the link of the page away as a link.
  frame.addEventListener("dragstart", (event) => event.preventDefault());
  frame.addEventListener(
    "click",
    (event) => {
      const node = hit(event);
      const drew = dragged;
      dragged = false;
      // With a modifier key the browser opens the page, in a new tab or window.
      if (node !== null && !drew && event.target === link && (event.metaKey || event.ctrlKey || event.shiftKey)) return;
      event.preventDefault();
      if (drew) return;
      if (node !== null) pick(node);
      else select(null);
    },
    true,
  );
  frame.addEventListener(
    "wheel",
    (event) => {
      event.preventDefault();
      if (hint) hint.hidden = true;
      const [x, y] = point(event);
      // A wheel turns in lines or pages on some systems; a pinch on a trackpad arrives as a
      // wheel with the Ctrl key and small steps.
      const turn = event.deltaY * (event.deltaMode === 1 ? 16 : event.deltaMode === 2 ? 400 : 1);
      zoom(Math.exp(turn * (event.ctrlKey ? 0.01 : 0.0015)), x, y);
    },
    { passive: false },
  );

  // Find a page: the best matches are listed, and the first one stands out in the graph.
  const tools = main.querySelector(".gx-tools");
  const search = main.querySelector("#gx-find");
  const results = main.querySelector("#gx-results");
  let found = [];
  let active = 0;
  const mark = () => {
    [...results.children].forEach((item, k) => item.classList.toggle("active", k === active));
    point_at(found.length ? found[active] : null);
    if (found.length && !inView(found[active])) centre(found[active]);
  };
  const find = () => {
    const query = search.value.trim().toLowerCase();
    found = [];
    active = 0;
    if (!query) {
      results.hidden = true;
      return point_at(null);
    }
    const ranked = [];
    lower.forEach((text, i) => {
      if (gone(i)) return;
      const rank = text === query ? 0 : text.startsWith(query) ? 1 : text.includes(" " + query) ? 2 : text.includes(query) ? 3 : -1;
      if (rank >= 0) ranked.push([rank, i]);
    });
    ranked.sort((a, b) => a[0] - b[0] || near[b[1]].length - near[a[1]].length || a[1] - b[1]);
    found = ranked.slice(0, 8).map((pair) => pair[1]);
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
  const choose = (i) => {
    results.hidden = true;
    search.value = "";
    found = [];
    point_at(null);
    select(i);
  };

  if (tools && search && results) {
    tools.hidden = false;
    // On a narrow screen the choices of what to show are folded away, and the graph has the room.
    const filters = tools.querySelector(".gx-filters");
    if (filters && window.matchMedia("(max-width: 40rem)").matches) filters.open = false;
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
      if (button) choose(+button.dataset.i);
    });
    document.addEventListener("click", (event) => {
      if (!event.target.closest(".gx-search")) results.hidden = true;
    });
    // A family of pages can be left out, and the graph narrowed to one topic or one state of
    // review: the pages outside it are left out, with their links.
    const after = () => {
      if (hover !== null && gone(hover)) point_at(null);
      if (selected !== null && gone(selected)) select(null);
      else if (selected !== null) describe(selected);
      show();
      if (!results.hidden) find();
    };
    const narrow = () => {
      const want = {};
      tools.querySelectorAll("select").forEach((choice) => (want[choice.name] = choice.value));
      for (let i = 0; i < count; i += 1) {
        off[i] = !!(want.topic && !topics[i].includes(want.topic)) || !!(want.review && review[i] !== want.review);
      }
      after();
    };
    tools.querySelectorAll("input[type=checkbox]").forEach((box) =>
      box.addEventListener("change", () => {
        if (box.checked) hidden.delete(box.name);
        else hidden.add(box.name);
        after();
      }),
    );
    tools.querySelectorAll("select").forEach((choice) => choice.addEventListener("change", narrow));
  }

  const fit = () => {
    view = { ...whole };
    show();
  };
  const buttons = main.querySelector(".gx-zoom");
  if (buttons) {
    buttons.hidden = false;
    buttons.addEventListener("click", (event) => {
      const button = event.target.closest("[data-zoom]");
      if (!button) return;
      if (button.dataset.zoom === "fit") fit();
      else zoom(button.dataset.zoom === "in" ? 0.7 : 1 / 0.7);
    });
  }
  if (hint) hint.hidden = false;

  // The keyboard: the arrow keys move the view, + and - zoom, 0 shows everything, / goes to
  // the search and Escape lets go of the page that is selected.
  document.addEventListener("keydown", (event) => {
    if (event.metaKey || event.ctrlKey || event.altKey) return;
    if (event.target instanceof Element && event.target.closest("input, select, textarea")) return;
    const step = 90 * unit();
    const move = { ArrowLeft: [-step, 0], ArrowRight: [step, 0], ArrowUp: [0, -step], ArrowDown: [0, step] }[event.key];
    if (move) {
      view.x += move[0];
      view.y += move[1];
      show();
    } else if (event.key === "+" || event.key === "=") zoom(0.7);
    else if (event.key === "-" || event.key === "_") zoom(1 / 0.7);
    else if (event.key === "0") fit();
    else if (event.key === "/" && search) search.focus();
    else if (event.key === "Escape" && selected !== null) select(null);
    else return;
    event.preventDefault();
  });

  // The picture has as many dots as the screen shows in its place. A new size empties it, so
  // it is drawn again at once.
  const measure = () => {
    size = [canvas.clientWidth || 1, canvas.clientHeight || 1];
    dense = Math.min(window.devicePixelRatio || 1, 3);
    canvas.width = Math.round(size[0] * dense);
    canvas.height = Math.round(size[1] * dense);
    draw();
  };
  dip();
  new ResizeObserver(measure).observe(canvas);
  measure();
  window.matchMedia("(prefers-color-scheme: dark)").addEventListener("change", () => {
    dip();
    show();
  });
  // The names are measured in the site's type, which may arrive after the first drawing.
  if (document.fonts && document.fonts.ready) {
    document.fonts.ready.then(() => {
      wide.fill(0);
      show();
    });
  }

  // A link from a page's neighbourhood names the page to show.
  const wanted = new URLSearchParams(window.location.search).get("at");
  const i = wanted ? address.findIndex((_, k) => slug(k) === wanted) : -1;
  if (i >= 0) {
    zoom(0.6);
    centre(i);
    select(i, false);
  }
})();
