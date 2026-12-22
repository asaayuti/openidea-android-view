(() => {
  "use strict";

  const TOOLBAR_ICONS = {
    refresh:
      '<path d="M13 8a5 5 0 1 1-1.3-3.4M13 3v2.5h-2.5" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round"/>',
    "select-opened-file":
      '<circle cx="8" cy="8" r="5" fill="none" stroke="currentColor" stroke-width="1.35"/><path d="M8 1.5v2.2M8 12.3v2.2M1.5 8h2.2M12.3 8h2.2" fill="none" stroke="currentColor" stroke-width="1.35" stroke-linecap="round"/>',
    "toggle-compact":
      '<path d="M2.2 4.5a1 1 0 0 1 1-1h3l1.2 1.4h5.4a1 1 0 0 1 1 1v5.6a1 1 0 0 1-1 1H3.2a1 1 0 0 1-1-1z" fill="none" stroke="currentColor" stroke-width="1.35" stroke-linejoin="round"/><circle cx="6.2" cy="8.5" r="1.4" fill="none" stroke="currentColor" stroke-width="1.3"/>',
    "expand-selected":
      '<path d="M5.2 6.2 8 3.4l2.8 2.8M5.2 9.8 8 12.6l2.8-2.8" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round"/>',
    "collapse-all":
      '<path d="M5.2 3.8 8 6.6l2.8-2.8M5.2 12.2 8 9.4l2.8 2.8" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round"/>',
  };

  const CHEVRON_SVG =
    '<path d="M4.5 2.8 7.7 6l-3.2 3.2" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round"/>';

  const FOLDER_BASE =
    '<path d="M2 4.2a1 1 0 0 1 1-1h3l1.2 1.3H13a1 1 0 0 1 1 1v6.2a1 1 0 0 1-1 1H3a1 1 0 0 1-1-1z" fill="currentColor" fill-opacity="0.16" stroke="currentColor" stroke-width="1.25" stroke-linejoin="round"/>';

  const FILE_BASE =
    '<path d="M4 2.2h5.2L12.5 5.5V13a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1V3.2a1 1 0 0 1 1-1z" fill="currentColor" fill-opacity="0.1" stroke="currentColor" stroke-width="1.2" stroke-linejoin="round"/><path d="M9 2.2v3.4h3.5" fill="none" stroke="currentColor" stroke-width="1.2" stroke-linejoin="round"/>';

  const ITEM_ICONS = {
    module: { cls: "ico-module", body: FOLDER_BASE + '<rect x="9.2" y="9.2" width="3.8" height="3.8" rx="0.6" fill="currentColor"/>' },
    folder: { cls: "ico-folder", body: FOLDER_BASE },
    "folder-source": { cls: "ico-source", body: FOLDER_BASE + '<path d="M6.2 7.5 4.8 9l1.4 1.5M9.8 7.5 11.2 9l-1.4 1.5" fill="none" stroke="currentColor" stroke-width="1.1" stroke-linecap="round" stroke-linejoin="round"/>' },
    "folder-test": { cls: "ico-test", body: FOLDER_BASE + '<path d="M6 9.2 7.4 10.6 10.2 7.4" fill="none" stroke="currentColor" stroke-width="1.2" stroke-linecap="round" stroke-linejoin="round"/>' },
    "folder-resources": { cls: "ico-res", body: FOLDER_BASE + '<circle cx="8" cy="8.8" r="1.7" fill="currentColor"/>' },
    package: { cls: "ico-folder", body: FOLDER_BASE + '<circle cx="6.2" cy="8.8" r="1.3" fill="none" stroke="currentColor" stroke-width="1.2"/>' },
    "file-manifest": { cls: "ico-manifest", body: FILE_BASE + '<path d="M5.5 9.8h5M5.5 11.6h3.2" stroke="currentColor" stroke-width="1.1" stroke-linecap="round"/>' },
    "file-kotlin": { cls: "ico-kotlin", body: '<path d="M3 3h10L8 8l5 5H3z" fill="currentColor" fill-opacity="0.85"/>' },
    "file-kotlin-script": { cls: "ico-kotlin", body: '<path d="M3 3h10L8 8l5 5H3z" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linejoin="round"/>' },
    "file-java": { cls: "ico-java", body: FILE_BASE + '<path d="M6.8 8.3v2.4a1.1 1.1 0 0 1-1.6.9" fill="none" stroke="currentColor" stroke-width="1.15" stroke-linecap="round"/>' },
    "file-gradle": { cls: "ico-gradle", body: '<path d="M3.2 10.8V7.2a4.8 4.8 0 0 1 8.2-3.4l-1.4 1.4a2.8 2.8 0 0 0-4.8 2v3.6a1.4 1.4 0 0 0 2.8 0V9.2H6.5" fill="none" stroke="currentColor" stroke-width="1.35" stroke-linecap="round" stroke-linejoin="round"/>' },
    "file-gradle-kts": { cls: "ico-gradle", body: '<path d="M3.2 10.8V7.2a4.8 4.8 0 0 1 8.2-3.4l-1.4 1.4a2.8 2.8 0 0 0-4.8 2v3.6a1.4 1.4 0 0 0 2.8 0V9.2H6.5" fill="none" stroke="currentColor" stroke-width="1.35" stroke-linecap="round" stroke-linejoin="round"/><circle cx="12.2" cy="11.8" r="1.7" fill="#9c7cff"/>' },
    "file-xml": { cls: "ico-xml", body: FILE_BASE + '<path d="M6 8.6 4.7 10 6 11.4M9.5 8.6 10.8 10l-1.3 1.4" fill="none" stroke="currentColor" stroke-width="1.1" stroke-linecap="round" stroke-linejoin="round"/>' },
    "file-xsd": { cls: "ico-xml", body: FILE_BASE },
    "file-toml": { cls: "ico-toml", body: FILE_BASE + '<path d="M5.6 8.5h4.3M7.75 8.5v3.2" stroke="currentColor" stroke-width="1.15" stroke-linecap="round"/>' },
    "file-properties": { cls: "ico-props", body: FILE_BASE + '<path d="M5.5 8.8h4.5M5.5 11.2h3" stroke="currentColor" stroke-width="1.1" stroke-linecap="round"/>' },
    "file-config": { cls: "ico-props", body: FILE_BASE + '<circle cx="7.7" cy="10" r="1.4" fill="none" stroke="currentColor" stroke-width="1.1"/>' },
    "file-json": { cls: "ico-json", body: FILE_BASE + '<path d="M6.4 8.2c-.6 0-.8.4-.8.9v.5c0 .3-.2.5-.5.5.3 0 .5.2.5.5v.5c0 .5.2.9.8.9M9.1 8.2c.6 0 .8.4.8.9v.5c0 .3.2.5.5.5-.3 0-.5.2-.5.5v.5c0 .5-.2.9-.8.9" fill="none" stroke="currentColor" stroke-width="1.05" stroke-linecap="round"/>' },
    "file-yaml": { cls: "ico-props", body: FILE_BASE },
    "file-image": { cls: "ico-image", body: FILE_BASE + '<circle cx="6.1" cy="8.7" r="0.9" fill="currentColor"/><path d="M4.6 12.1 7 9.8l1.6 1.4 1.3-1.2 1.2 2.1" fill="none" stroke="currentColor" stroke-width="1.05" stroke-linejoin="round"/>' },
    "file-font": { cls: "ico-muted", body: FILE_BASE },
    "file-md": { cls: "ico-muted", body: FILE_BASE },
    "file-text": { cls: "ico-muted", body: FILE_BASE },
    "file-proto": { cls: "ico-props", body: FILE_BASE },
    "file-archive": { cls: "ico-muted", body: FILE_BASE },
    "file-binary": { cls: "ico-muted", body: FILE_BASE },
    file: { cls: "ico-muted", body: FILE_BASE },
  };

  function makeSvg(body, viewBox = "0 0 16 16") {
    const parser = new DOMParser();
    const doc = parser.parseFromString(
      `<svg xmlns="http://www.w3.org/2000/svg" viewBox="${viewBox}" aria-hidden="true">${body}</svg>`,
      "image/svg+xml"
    );
    return document.importNode(doc.documentElement, true);
  }

  function post(payload) {
    if (window.openidea && typeof window.openidea.postMessage === "function") {
      window.openidea.postMessage(JSON.stringify(payload));
    }
  }

  const treeEl = document.getElementById("tree");
  const emptyEl = document.getElementById("empty");
  const statusEl = document.getElementById("status");
  const compactBtn = document.querySelector('[data-action="toggle-compact"]');

  // Hydrate toolbar icons
  for (const btn of document.querySelectorAll(".icon-btn[data-action]")) {
    const action = btn.dataset.action;
    const svgBody = TOOLBAR_ICONS[action];
    if (svgBody) btn.appendChild(makeSvg(svgBody));
    btn.addEventListener("click", () => {
      post({ op: action });
    });
  }

  let currentItems = [];
  let itemByKey = new Map();
  let selectedKey = null;

  function computeDepth(item) {
    let depth = 0;
    let parent = item.parent;
    const guard = 64;
    while (parent && depth < guard) {
      depth += 1;
      const p = itemByKey.get(parent);
      parent = p ? p.parent : null;
    }
    return depth;
  }

  function updateCompactButton(compact) {
    if (!compactBtn) return;
    const label = compact ? "Uncompact Middle Packages" : "Compact Middle Packages";
    compactBtn.title = label;
    compactBtn.setAttribute("aria-label", label);
  }

  function updateSelectionDom(scrollIntoView) {
    const rows = treeEl.querySelectorAll(".row");
    for (const row of rows) {
      const active = row.dataset.key === selectedKey;
      row.setAttribute("aria-selected", active ? "true" : "false");
      if (active && scrollIntoView) {
        row.scrollIntoView({ block: "nearest" });
      }
    }
  }

  function selectKey(key, notifyHost = true, scrollIntoView = false) {
    selectedKey = key;
    updateSelectionDom(scrollIntoView);
    if (notifyHost && key != null) {
      post({ op: "select", key });
    }
  }

  function renderTree(items, revealKey) {
    currentItems = Array.isArray(items) ? items : [];
    itemByKey = new Map(currentItems.map((it) => [it.key, it]));

    const frag = document.createDocumentFragment();
    for (const item of currentItems) {
      const depth = computeDepth(item);
      const row = document.createElement("div");
      row.className = "row";
      row.setAttribute("role", "treeitem");
      row.setAttribute("aria-level", String(depth + 1));
      row.setAttribute("aria-selected", item.key === selectedKey ? "true" : "false");
      if (item.expandable) {
        row.setAttribute("aria-expanded", item.expanded ? "true" : "false");
      }
      row.dataset.key = item.key;
      row.style.paddingLeft = `${depth * 14 + 6}px`;
      row.title = item.detail ? `${item.label} ${item.detail}` : item.label;

      const chev = document.createElement("span");
      chev.className = item.expandable
        ? item.expanded
          ? "chevron expanded"
          : "chevron"
        : "chevron placeholder";
      chev.appendChild(makeSvg(CHEVRON_SVG, "0 0 12 12"));
      if (item.expandable) {
        chev.addEventListener("click", (e) => {
          e.stopPropagation();
          selectKey(item.key, false);
          post({ op: item.expanded ? "collapse" : "expand", key: item.key });
        });
      }
      row.appendChild(chev);

      const iconWrap = document.createElement("span");
      const iconMeta = ITEM_ICONS[item.icon] || ITEM_ICONS.file;
      iconWrap.className = `item-icon ${iconMeta.cls}`;
      iconWrap.appendChild(makeSvg(iconMeta.body));
      row.appendChild(iconWrap);

      const labelEl = document.createElement("span");
      labelEl.className = "label";
      labelEl.textContent = item.label;
      row.appendChild(labelEl);

      if (item.detail) {
        const detailEl = document.createElement("span");
        detailEl.className = "detail";
        detailEl.textContent = item.detail;
        row.appendChild(detailEl);
      }

      row.addEventListener("click", () => {
        selectKey(item.key, true);
        treeEl.focus({ preventScroll: true });
      });

      row.addEventListener("dblclick", () => {
        selectKey(item.key, false);
        post({ op: "activate", key: item.key });
      });

      frag.appendChild(row);
    }

    treeEl.replaceChildren(frag);

    if (revealKey) {
      selectedKey = revealKey;
      updateSelectionDom(true);
    }
  }

  function applyState(state) {
    updateCompactButton(Boolean(state.compact));
    selectedKey = state.selectedKey ?? null;

    if (state.kind === "message") {
      treeEl.hidden = true;
      emptyEl.hidden = false;
      emptyEl.textContent = state.message || "No content.";
      statusEl.hidden = true;
      return;
    }

    emptyEl.hidden = true;
    treeEl.hidden = false;
    renderTree(state.items || [], state.revealKey || null);

    if (state.status) {
      statusEl.hidden = false;
      statusEl.textContent = state.status;
    } else {
      statusEl.hidden = true;
      statusEl.textContent = "";
    }
  }

  treeEl.addEventListener("keydown", (e) => {
    if (!currentItems.length) return;
    const idx = currentItems.findIndex((it) => it.key === selectedKey);

    if (e.key === "ArrowDown") {
      e.preventDefault();
      const next = idx < currentItems.length - 1 ? idx + 1 : currentItems.length - 1;
      selectKey(currentItems[Math.max(0, next)].key, true, true);
    } else if (e.key === "ArrowUp") {
      e.preventDefault();
      const prev = idx > 0 ? idx - 1 : 0;
      selectKey(currentItems[prev].key, true, true);
    } else if (e.key === "Home") {
      e.preventDefault();
      selectKey(currentItems[0].key, true, true);
    } else if (e.key === "End") {
      e.preventDefault();
      selectKey(currentItems[currentItems.length - 1].key, true, true);
    } else if (e.key === "ArrowRight" && idx >= 0) {
      e.preventDefault();
      const item = currentItems[idx];
      if (!item.expandable) return;
      if (!item.expanded) {
        post({ op: "expand", key: item.key });
      } else if (idx + 1 < currentItems.length && currentItems[idx + 1].parent === item.key) {
        selectKey(currentItems[idx + 1].key, true, true);
      }
    } else if (e.key === "ArrowLeft" && idx >= 0) {
      e.preventDefault();
      const item = currentItems[idx];
      if (item.expandable && item.expanded) {
        post({ op: "collapse", key: item.key });
      } else if (item.parent) {
        selectKey(item.parent, true, true);
      }
    } else if (e.key === "Enter" && idx >= 0) {
      e.preventDefault();
      post({ op: "activate", key: currentItems[idx].key });
    }
  });

  if (window.openidea && typeof window.openidea.onMessage === "function") {
    window.openidea.onMessage((text) => {
      try {
        const msg = JSON.parse(text);
        if (msg && msg.op === "state") {
          applyState(msg);
        }
      } catch {
        // Ignore malformed messages.
      }
    });
  }

  post({ op: "ready" });
})();
