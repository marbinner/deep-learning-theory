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
