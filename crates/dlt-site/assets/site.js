// Search box: title, alias and summary matching over a small static index.
(() => {
  const prefix = document.body.dataset.prefix || "";
  const input = document.getElementById("search-input");
  const list = document.getElementById("search-results");
  if (!input || !list) return;

  let index = null;
  let shown = [];
  let active = -1;

  const load = () =>
    index
      ? Promise.resolve(index)
      : fetch(prefix + "search.json")
          .then((response) => response.json())
          .then((data) => (index = data));

  // Lower is better; -1 means no match.
  const rank = (entry, query) => {
    const title = entry.t.toLowerCase();
    const aliases = entry.a.map((alias) => alias.toLowerCase());
    if (title === query || aliases.includes(query)) return 0;
    if (title.startsWith(query)) return 1;
    if (aliases.some((alias) => alias.startsWith(query))) return 2;
    if (title.includes(query)) return 3;
    if (aliases.some((alias) => alias.includes(query))) return 4;
    if (entry.s.toLowerCase().includes(query)) return 5;
    return -1;
  };

  const close = () => {
    list.hidden = true;
    list.replaceChildren();
    shown = [];
    active = -1;
  };

  const highlight = () => {
    [...list.children].forEach((item, i) => item.classList.toggle("active", i === active));
  };

  const update = () => {
    const query = input.value.trim().toLowerCase();
    if (!query) return close();
    load().then((entries) => {
      shown = entries
        .map((entry) => ({ entry, score: rank(entry, query) }))
        .filter((hit) => hit.score >= 0)
        .sort((a, b) => a.score - b.score || a.entry.t.localeCompare(b.entry.t))
        .slice(0, 12)
        .map((hit) => hit.entry);
      active = shown.length ? 0 : -1;
      list.replaceChildren(
        ...(shown.length
          ? shown.map((entry) => {
              const item = document.createElement("li");
              const link = document.createElement("a");
              link.href = prefix + entry.u;
              link.append(entry.t);
              const kind = document.createElement("span");
              kind.className = "kind";
              kind.textContent = entry.k;
              const description = document.createElement("span");
              description.className = "desc";
              description.textContent = entry.s;
              link.append(kind, description);
              item.append(link);
              return item;
            })
          : [Object.assign(document.createElement("li"), { className: "empty", textContent: "No page matches." })]),
      );
      list.hidden = false;
      highlight();
    });
  };

  input.addEventListener("input", update);
  input.addEventListener("focus", update);
  input.addEventListener("keydown", (event) => {
    if (event.key === "ArrowDown" || event.key === "ArrowUp") {
      if (!shown.length) return;
      event.preventDefault();
      active = (active + (event.key === "ArrowDown" ? 1 : -1) + shown.length) % shown.length;
      highlight();
    } else if (event.key === "Escape") {
      close();
    }
  });
  input.form.addEventListener("submit", (event) => {
    event.preventDefault();
    if (active >= 0) window.location.href = prefix + shown[active].u;
  });
  document.addEventListener("click", (event) => {
    if (!input.form.contains(event.target)) close();
  });
})();

// Cards: a preview for every link to a page and for every symbol in a formula. Each card is
// a small file that is fetched the first time it is needed.
(() => {
  const prefix = document.body.dataset.prefix || "";
  const cache = new Map();
  const pop = document.createElement("div");
  pop.className = "card-pop";
  pop.id = "card-pop";
  pop.setAttribute("role", "tooltip");
  pop.hidden = true;
  document.body.append(pop);

  let anchor = null; // the element whose card is shown or about to be
  let showTimer = 0;
  let hideTimer = 0;

  // The address of the card for an element, or null if it has none.
  const cardFor = (el) => {
    if (el.dataset.sym !== undefined) return "cards/s/" + el.dataset.sym + ".html";
    const href = el.getAttribute("href") || "";
    const wanted = href.match(/(?:^|\/)wanted\/#(.+)$/);
    if (wanted) return "cards/w/" + wanted[1] + ".html";
    const note = href.match(/(?:^|\/)wiki\/([^\/#]+)\/(?:#.*)?$/);
    if (note && el.pathname !== window.location.pathname) return "cards/n/" + note[1] + ".html";
    return null;
  };

  const target = (node) => {
    if (!(node instanceof Element) || node.closest(".card-pop")) return null;
    const el = node.closest("[data-sym], a.wikilink");
    return el && cardFor(el) ? el : null;
  };

  const load = (address) => {
    if (!cache.has(address)) {
      cache.set(
        address,
        fetch(prefix + address)
          .then((response) => (response.ok ? response.text() : ""))
          .catch(() => ""),
      );
    }
    return cache.get(address);
  };

  const place = (el, x) => {
    // A link that wraps has one box per line; take the one under the pointer.
    const boxes = [...el.getClientRects()];
    const box = boxes.find((b) => x >= b.left && x <= b.right) || boxes[0] || el.getBoundingClientRect();
    const margin = 8;
    const width = pop.offsetWidth;
    const height = pop.offsetHeight;
    const left = Math.max(margin, Math.min((x ?? box.left) - 24, window.innerWidth - width - margin));
    const below = box.bottom + 6;
    const above = box.top - 6 - height;
    const top = below + height > window.innerHeight - margin && above > margin ? above : below;
    pop.style.left = left + window.scrollX + "px";
    pop.style.top = top + window.scrollY + "px";
  };

  const hide = () => {
    clearTimeout(showTimer);
    clearTimeout(hideTimer);
    if (anchor) anchor.removeAttribute("aria-describedby");
    anchor = null;
    pop.hidden = true;
  };

  const show = (el, x) => {
    clearTimeout(hideTimer);
    anchor = el;
    load(cardFor(el)).then((html) => {
      if (anchor !== el || !html) return;
      pop.innerHTML = html;
      // Cards are written with links from the site root.
      pop.querySelectorAll("a[href]").forEach((a) => {
        const href = a.getAttribute("href");
        if (!/^([a-z]+:|#|\/)/i.test(href)) a.setAttribute("href", prefix + href);
      });
      // The browser's own tooltip would cover the card.
      if (el.title) {
        el.dataset.title = el.title;
        el.removeAttribute("title");
      }
      pop.hidden = false;
      place(el, x);
      el.setAttribute("aria-describedby", pop.id);
    });
  };

  const later = (fn, ms) => setTimeout(fn, ms);

  document.addEventListener("mouseover", (event) => {
    if (pop.contains(event.target)) return clearTimeout(hideTimer);
    const el = target(event.target);
    if (!el) return;
    clearTimeout(hideTimer);
    if (el === anchor) return;
    clearTimeout(showTimer);
    load(cardFor(el)); // start fetching while the pointer rests
    const x = event.clientX;
    showTimer = later(() => show(el, x), 280);
  });
  document.addEventListener("mouseout", (event) => {
    const to = event.relatedTarget;
    if (to instanceof Node && (pop.contains(to) || (anchor && anchor.contains(to)))) return;
    clearTimeout(showTimer);
    hideTimer = later(hide, 220);
  });
  // Keyboard: a link shows its card while it has the focus.
  document.addEventListener("focusin", (event) => {
    const el = target(event.target);
    if (el) show(el);
  });
  document.addEventListener("focusout", (event) => {
    if (anchor && !pop.contains(event.relatedTarget)) hideTimer = later(hide, 150);
  });
  document.addEventListener("keydown", (event) => {
    if (event.key === "Escape") hide();
  });
  // A page of the graph that is pressed is about to be dragged or opened.
  document.addEventListener("pointerdown", (event) => {
    if (event.target instanceof Element && event.target.closest("svg.gx")) hide();
  });
  // Touch: a symbol is not a link, so a tap can show its card. A tap elsewhere closes it.
  document.addEventListener("click", (event) => {
    if (pop.contains(event.target)) return;
    const el = target(event.target);
    if (el && el.dataset.sym !== undefined) {
      clearTimeout(showTimer);
      show(el, event.clientX);
    } else if (!pop.hidden) {
      hide();
    }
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

// The part of the tool that runs here, compiled to WebAssembly. It is fetched once, when a page
// first needs it.
const wasmModule = (() => {
  let module = null;
  const load = () =>
    module ||
    (module = fetch((document.body.dataset.prefix || "") + "assets/dlt.wasm")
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

// Figures: the readout under the pointer, and the controls. A figure is drawn when the site is
// built; the controls draw it again with the same code, compiled to WebAssembly. A page shows
// a figure closed, and nothing is set up or fetched for it until the reader opens it.
(() => {
  const widgets = document.querySelectorAll(".widget[data-widget]");
  if (!widgets.length) return;
  const SVG = "http://www.w3.org/2000/svg";
  const shape = (name, attributes) => {
    const element = document.createElementNS(SVG, name);
    Object.entries(attributes).forEach(([key, value]) => element.setAttribute(key, value));
    return element;
  };

  // The readout: a line at the nearest position on the horizontal axis, a dot on each series
  // and a box with every value there. It also follows the arrow keys when the picture has
  // the focus. Everything it shows is in the table under the figure as well.
  const attach = (body) => {
    const svg = body.querySelector("svg.fig");
    if (!svg) return;
    let data;
    try {
      data = JSON.parse(svg.dataset.hover);
    } catch {
      return;
    }
    if (!data.rows.length) return;
    const [, top, , height] = data.plot;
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
    const hide = () => {
      current = -1;
      cross.setAttribute("visibility", "hidden");
      tip.hidden = true;
    };
    const show = (index) => {
      if (index === current) return;
      current = index;
      const row = data.rows[index];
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
      // Beside the line, on the side that has room; over the plot where neither side has.
      const box = svg.getBoundingClientRect();
      const frame = body.getBoundingClientRect();
      const scale = box.width / svg.viewBox.baseVal.width;
      const x = box.left - frame.left + row.x * scale;
      const room = frame.width - tip.offsetWidth;
      const beside = x + 14 <= room ? x + 14 : x - 14 - tip.offsetWidth;
      if (beside >= 0) {
        tip.style.left = beside + "px";
        tip.style.top = box.top - frame.top + (top + 6) * scale + "px";
      } else {
        // No room on either side: under the picture, so that the data stays in view.
        tip.style.left = Math.max(0, Math.min(x - tip.offsetWidth / 2, room)) + "px";
        tip.style.top = box.bottom - frame.top + 4 + "px";
      }
    };
    const nearest = (event) => {
      const box = svg.getBoundingClientRect();
      const x = ((event.clientX - box.left) / box.width) * svg.viewBox.baseVal.width;
      let best = 0;
      data.rows.forEach((row, i) => {
        if (Math.abs(row.x - x) < Math.abs(data.rows[best].x - x)) best = i;
      });
      return best;
    };
    svg.addEventListener("pointermove", (event) => show(nearest(event)));
    svg.addEventListener("pointerdown", (event) => show(nearest(event)));
    svg.addEventListener("pointerleave", hide);
    svg.addEventListener("blur", hide);
    svg.addEventListener("keydown", (event) => {
      const last = data.rows.length - 1;
      const from = current < 0 ? Math.floor(last / 2) : current;
      const to = { ArrowLeft: from - 1, ArrowRight: from + 1, Home: 0, End: last }[event.key];
      if (event.key === "Escape") hide();
      if (to === undefined) return;
      event.preventDefault();
      show(Math.min(last, Math.max(0, to)));
    });
  };

  const setUp = (widget) => {
    const body = widget.querySelector(".fig-body");
    if (!body) return;
    attach(body);
    const form = widget.querySelector(".fig-controls");
    if (!form || !window.WebAssembly) return;

    wasmModule
      .load()
      .then((wasm) => {
        let seed = 0;
        let width = 0;
        let waiting = false;
        const draw = () => {
          waiting = false;
          // A figure that is closed has no width, and is drawn when it is opened again.
          if (!body.clientWidth) return;
          width = Math.round(body.clientWidth);
          const request = ["figure", widget.dataset.widget, "seed=" + seed, "width=" + width];
          form.querySelectorAll("input").forEach((input) => request.push(input.name + "=" + input.value));
          let answer;
          try {
            answer = wasmModule.call(wasm, request.join("\n"));
          } catch {
            return;
          }
          const table = body.querySelector(".fig-table");
          const open = table && table.open;
          const focused = document.activeElement === body.querySelector("svg.fig");
          // The answer is markup that the module wrote and escaped itself.
          body.innerHTML = answer;
          if (open) body.querySelector(".fig-table").open = true;
          attach(body);
          if (focused) body.querySelector("svg.fig").focus();
        };
        const redraw = () => {
          if (waiting) return;
          waiting = true;
          requestAnimationFrame(draw);
        };
        form.addEventListener("input", (event) => {
          const input = event.target;
          const output = input.parentElement.querySelector("output");
          if (output) output.textContent = input.dataset.labels ? input.dataset.labels.split("|")[input.value] : input.value;
          redraw();
        });
        form.addEventListener("submit", (event) => event.preventDefault());
        const again = form.querySelector(".fig-resample");
        if (again)
          again.addEventListener("click", () => {
            seed += 1;
            redraw();
          });
        form.hidden = false;
        // The picture is drawn for the width it is given, so that its text keeps its size.
        new ResizeObserver(() => {
          if (body.clientWidth && Math.round(body.clientWidth) !== width) redraw();
        }).observe(body);
      })
      .catch(() => {});
  };
  widgets.forEach((widget) => {
    if (widget.open) return setUp(widget);
    const opened = () => {
      if (!widget.open) return;
      widget.removeEventListener("toggle", opened);
      setUp(widget);
    };
    widget.addEventListener("toggle", opened);
  });
})();

// A drawing that is wider than the window scrolls sideways. It starts in the middle, where
// the neighbourhood of a page has the page itself.
document.querySelectorAll(".neighbourhood .graph-scroll").forEach((box) => {
  box.scrollLeft = (box.scrollWidth - box.clientWidth) / 2;
});

// The graph of all pages. It is drawn when the site is built; here it can be moved, zoomed,
// searched and filtered, and a page that is dragged pulls its neighbours along, by the same
// simulation that laid the graph out.
(() => {
  const svg = document.querySelector("svg.gx");
  if (!svg) return;
  const nodes = [...svg.querySelectorAll(".gn")];
  const lines = [...svg.querySelectorAll(".gx-links line")];
  const at = nodes.map((node) => node.getAttribute("transform").match(/-?[\d.]+/g).map(Number));
  const near = nodes.map(() => new Set());
  lines.forEach((line) => {
    near[+line.dataset.a].add(+line.dataset.b);
    near[+line.dataset.b].add(+line.dataset.a);
  });
  const place = (i, x, y) => {
    at[i] = [x, y];
    nodes[i].setAttribute("transform", "translate(" + x + " " + y + ")");
  };
  const join = () =>
    lines.forEach((line) => {
      const [a, b] = [at[+line.dataset.a], at[+line.dataset.b]];
      line.setAttribute("x1", a[0]);
      line.setAttribute("y1", a[1]);
      line.setAttribute("x2", b[0]);
      line.setAttribute("y2", b[1]);
    });

  // Names must not lie over each other. Going from the page with the most links down, a page
  // shows its name if there is room for it; the others show theirs when they are pointed at.
  const order = nodes.map((_, i) => i).sort((a, b) => near[b].size - near[a].size || a - b);
  const family = nodes.map((node) => [...node.classList].find((name) => name.startsWith("g-")).slice(2));
  const room = nodes.map((node) => [
    node.querySelector("text").textContent.length * 6.2,
    +node.querySelector("circle").getAttribute("r") + 2,
  ]);
  const names = () => {
    const scale = Math.max(view.w / svg.clientWidth, view.h / svg.clientHeight) || 1;
    const shown = order.filter((i) => !svg.classList.contains("hide-" + family[i]) && !nodes[i].classList.contains("off"));
    // What is in the way: first every dot.
    const kept = shown.map((i) => {
      const r = (room[i][1] - 2) * scale;
      return [at[i][0] - r, at[i][1] - r, 2 * r, 2 * r];
    });
    for (const i of shown) {
      const [w, h] = [room[i][0] * scale, 13 * scale];
      const [x, y] = [at[i][0] - w / 2, at[i][1] + room[i][1] * scale];
      const clash = kept.some((k) => x < k[0] + k[2] && k[0] < x + w && y < k[1] + k[3] && k[1] < y + h);
      nodes[i].classList.toggle("quiet", clash);
      if (!clash) kept.push([x, y, w, h]);
    }
  };

  // The part of the plane that is shown.
  const all = svg.viewBox.baseVal;
  const whole = { x: all.x, y: all.y, w: all.width, h: all.height };
  let view = { ...whole };
  const show = () => {
    svg.setAttribute("viewBox", [view.x, view.y, view.w, view.h].join(" "));
    svg.style.setProperty("--gx-scale", Math.max(view.w / svg.clientWidth, view.h / svg.clientHeight));
    names();
  };
  // A point of the window in the coordinates of the graph. The picture keeps its proportions,
  // so one scale holds for both directions and the rest of the frame is margin.
  const point = (event) => {
    const box = svg.getBoundingClientRect();
    const scale = Math.max(view.w / box.width, view.h / box.height);
    return [
      view.x + view.w / 2 + (event.clientX - box.left - box.width / 2) * scale,
      view.y + view.h / 2 + (event.clientY - box.top - box.height / 2) * scale,
      scale,
    ];
  };
  const zoom = (factor, x = view.x + view.w / 2, y = view.y + view.h / 2) => {
    const w = Math.min(whole.w * 4, Math.max(whole.w / 12, view.w * factor));
    const ratio = w / view.w;
    view = { x: x - (x - view.x) * ratio, y: y - (y - view.y) * ratio, w, h: view.h * ratio };
    show();
  };
  const centre = (i) => {
    view = { ...view, x: at[i][0] - view.w / 2, y: at[i][1] - view.h / 2 };
    show();
  };

  // A page and its neighbours stand out while the pointer or the focus is on it.
  const light = (i) => {
    svg.classList.toggle("dim", i !== null);
    nodes.forEach((node, k) => node.classList.toggle("lit", i !== null && (k === i || near[i].has(k))));
    lines.forEach((line) => line.classList.toggle("lit", i !== null && (+line.dataset.a === i || +line.dataset.b === i)));
  };
  nodes.forEach((node, i) => {
    node.addEventListener("pointerenter", () => light(i));
    node.addEventListener("pointerleave", () => light(null));
    node.addEventListener("focus", () => {
      // A page reached with the keyboard is brought into view.
      const [x, y] = at[i];
      if (x < view.x || x > view.x + view.w || y < view.y || y > view.y + view.h) centre(i);
      light(i);
    });
    node.addEventListener("blur", () => light(null));
  });

  // Dragging. The background moves the view. A page moves itself, and with the module loaded
  // the simulation moves the others; a drag is not a click, so it does not open the page.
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
    const frame = () => {
      const answer = wasm && ask("step\n2");
      if (!answer) return (running = false);
      const [state, places] = answer.split("\n");
      places.split(" ").forEach((text, i) => {
        const [x, y] = text.split(",").map(Number);
        place(i, x, y);
      });
      join();
      names();
      if (state === "move" || drag) requestAnimationFrame(frame);
      else running = false;
    };
    requestAnimationFrame(frame);
  };
  const begin = () => {
    if (started) return;
    started = true;
    wasmModule
      .load()
      .then((exports) => {
        wasm = exports;
        const links = lines.map((line) => line.dataset.a + "-" + line.dataset.b).join(" ");
        ask("start\n" + at.map((p) => p.join(",")).join(" ") + "\n" + links);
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
    svg.classList.remove("moving");
    run();
  };
  svg.addEventListener("pointerdown", (event) => {
    if (event.button !== 0) return;
    fingers.set(event.pointerId, [event.clientX, event.clientY]);
    svg.setPointerCapture(event.pointerId);
    if (fingers.size > 1) return drop();
    const node = event.target.closest(".gn");
    drag = { node: node ? +node.dataset.i : null, last: [event.clientX, event.clientY], travel: 0, moved: false };
  });
  svg.addEventListener("pointermove", (event) => {
    if (!fingers.has(event.pointerId)) return;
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
    drag.moved = true;
    svg.classList.add("moving");
    const [x, y, scale] = point(event);
    if (drag.node === null) {
      view.x -= dx * scale;
      view.y -= dy * scale;
      show();
      return;
    }
    begin();
    place(drag.node, x, y);
    if (wasm) {
      ask("hold\n" + drag.node + " " + x + " " + y);
      run();
    } else {
      join();
    }
  });
  const lift = (event) => {
    fingers.delete(event.pointerId);
    drop();
  };
  svg.addEventListener("pointerup", lift);
  svg.addEventListener("pointercancel", lift);
  svg.addEventListener(
    "click",
    (event) => {
      if (dragged) event.preventDefault();
      dragged = false;
    },
    true,
  );
  svg.addEventListener(
    "wheel",
    (event) => {
      if (!event.ctrlKey && !event.metaKey) return;
      event.preventDefault();
      const [x, y] = point(event);
      zoom(Math.exp(event.deltaY * 0.0025), x, y);
    },
    { passive: false },
  );

  // The bar above the graph: find a page, show or hide a family, zoom.
  const bar = document.querySelector(".gx-bar");
  const find = (text) => {
    const query = text.trim().toLowerCase();
    nodes.forEach((node) => node.classList.remove("found"));
    if (!query) return light(null);
    // The pages of a family that is hidden are not found.
    const names = nodes.map((node) => (getComputedStyle(node).display === "none" ? "" : node.dataset.name));
    let i = names.findIndex((name) => name === query);
    if (i < 0) i = names.findIndex((name) => name.startsWith(query));
    if (i < 0) i = names.findIndex((name) => name.includes(query));
    if (i < 0) return light(null);
    nodes[i].classList.add("found");
    light(i);
    centre(i);
  };
  if (bar) {
    bar.hidden = false;
    bar.addEventListener("submit", (event) => event.preventDefault());
    const search = bar.querySelector("#gx-find");
    bar.querySelectorAll("input[type=checkbox]").forEach((box) =>
      box.addEventListener("change", () => {
        svg.classList.toggle("hide-" + box.name, !box.checked);
        names();
        find(search.value);
      }),
    );
    search.addEventListener("input", () => find(search.value));
    // One topic, one state of review: the pages outside it are left out, with their links.
    const narrow = () => {
      const want = {};
      bar.querySelectorAll("select").forEach((select) => (want[select.name] = select.value));
      const off = nodes.map(
        (node) =>
          (want.topic && !(node.dataset.topic || "").split(" ").includes(want.topic)) ||
          (want.review && node.dataset.review !== want.review),
      );
      nodes.forEach((node, i) => node.classList.toggle("off", !!off[i]));
      lines.forEach((line) => line.classList.toggle("off", !!(off[+line.dataset.a] || off[+line.dataset.b])));
      names();
      find(search.value);
    };
    bar.querySelectorAll("select").forEach((select) => select.addEventListener("change", narrow));
    // The graph over the whole window, until the button is pressed again or Escape is.
    const box = svg.closest(".gx-box");
    const wide = bar.querySelector("[data-zoom=wide]");
    const widen = (on) => {
      box.classList.toggle("wide", on);
      wide.setAttribute("aria-pressed", on);
      wide.textContent = on ? "Back to the page" : "Full window";
      show();
    };
    document.addEventListener("keydown", (event) => {
      if (event.key === "Escape" && box.classList.contains("wide")) widen(false);
    });
    bar.querySelectorAll("[data-zoom]").forEach((button) =>
      button.addEventListener("click", () => {
        if (button.dataset.zoom === "wide") {
          widen(!box.classList.contains("wide"));
        } else if (button.dataset.zoom === "fit") {
          view = { ...whole };
          show();
        } else {
          zoom(button.dataset.zoom === "in" ? 0.7 : 1 / 0.7);
        }
      }),
    );
  }

  show();
  window.addEventListener("resize", show);

  // A link from a page's neighbourhood names the page to show.
  const wanted = new URLSearchParams(window.location.search).get("at");
  const i = wanted ? nodes.findIndex((node) => node.getAttribute("href").endsWith("/wiki/" + wanted + "/")) : -1;
  if (i >= 0) {
    nodes[i].classList.add("found");
    zoom(0.6);
    centre(i);
    light(i);
  }
})();
