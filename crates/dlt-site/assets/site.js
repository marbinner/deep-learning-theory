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
