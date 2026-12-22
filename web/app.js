(() => {
  "use strict";

  const TOOLBAR_ICONS = {
    "select-opened-file":
      '<circle cx="8" cy="8" r="5" fill="none" stroke="currentColor" stroke-width="1.35"/><path d="M8 1.5v2.2M8 12.3v2.2M1.5 8h2.2M12.3 8h2.2" fill="none" stroke="currentColor" stroke-width="1.35" stroke-linecap="round"/>',
    "expand-selected":
      '<path d="M5.2 6.2 8 3.4l2.8 2.8M5.2 9.8 8 12.6l2.8-2.8" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round"/>',
    "collapse-all":
      '<path d="M5.2 3.8 8 6.6l2.8-2.8M5.2 12.2 8 9.4l2.8 2.8" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round"/>',
    "view-options":
      '<path d="M2.5 5h11M2.5 11h11" fill="none" stroke="currentColor" stroke-width="1.35" stroke-linecap="round"/><circle cx="6" cy="5" r="1.7" fill="var(--openidea-bg, #2b2d30)" stroke="currentColor" stroke-width="1.3"/><circle cx="10.2" cy="11" r="1.7" fill="var(--openidea-bg, #2b2d30)" stroke="currentColor" stroke-width="1.3"/>',
  };

  const CHECK_SVG =
    '<path d="M3 8.2 6.2 11.4 13 4.6" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>';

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
  const bodyEl = document.getElementById("body");
  const emptyEl = document.getElementById("empty");
  const statusEl = document.getElementById("status");
  const optionsBtn = document.getElementById("options-btn");
  const optionsMenu = document.getElementById("options-menu");
  const contextMenu = document.getElementById("context-menu");
  const menuCompact = document.getElementById("menu-compact");
  const menuFlatten = document.getElementById("menu-flatten");
  const menuAlwaysSelect = document.getElementById("menu-always-select");

  let viewState = { compact: true, flatten: false, alwaysSelect: false };

  function closeContextMenu() {
    if (!contextMenu || contextMenu.hidden) return;
    contextMenu.hidden = true;
    contextMenu.replaceChildren();
  }

  function setMenuOpen(open) {
    if (!optionsBtn || !optionsMenu) return;
    if (open) closeContextMenu();
    optionsMenu.hidden = !open;
    optionsBtn.setAttribute("aria-expanded", open ? "true" : "false");
    if (open) {
      const rect = optionsBtn.getBoundingClientRect();
      const menuWidth = optionsMenu.offsetWidth || 220;
      const rightEdge = Math.max(6, Math.min(rect.right, window.innerWidth - 6));
      const left = Math.max(6, rightEdge - menuWidth);
      optionsMenu.style.top = `${Math.round(rect.bottom + 3)}px`;
      optionsMenu.style.left = `${Math.round(left)}px`;
      optionsMenu.style.right = "auto";
      const first = Array.from(optionsMenu.querySelectorAll(".menu-item")).find((el) => !el.disabled);
      if (first) first.focus({ preventScroll: true });
    }
  }

  function closeMenu(restoreFocus = false) {
    if (!optionsMenu || optionsMenu.hidden) return;
    setMenuOpen(false);
    if (restoreFocus && optionsBtn) optionsBtn.focus({ preventScroll: true });
  }

  function makeMenuItem({ label, checked = null, disabled = false, onSelect }) {
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = "menu-item";
    if (checked === null) {
      btn.setAttribute("role", "menuitem");
    } else {
      btn.setAttribute("role", "menuitemcheckbox");
      btn.setAttribute("aria-checked", checked ? "true" : "false");
    }
    btn.disabled = disabled;

    const check = document.createElement("span");
    check.className = "menu-check";
    check.setAttribute("aria-hidden", "true");
    if (checked) check.appendChild(makeSvg(CHECK_SVG));
    btn.appendChild(check);

    const text = document.createElement("span");
    text.className = "menu-label";
    text.textContent = label;
    btn.appendChild(text);

    btn.addEventListener("click", (e) => {
      e.stopPropagation();
      if (disabled) return;
      closeContextMenu();
      onSelect();
    });
    return btn;
  }

  function makeMenuSeparator() {
    const sep = document.createElement("div");
    sep.className = "menu-separator";
    sep.setAttribute("role", "separator");
    return sep;
  }

  function openContextMenu(clientX, clientY, item) {
    if (!contextMenu) return;
    closeMenu();
    const frag = document.createDocumentFragment();

    if (item && !item.expandable) {
      // File context menu
      frag.appendChild(
        makeMenuItem({
          label: "Open",
          onSelect: () => post({ op: "activate", key: item.key }),
        })
      );
      frag.appendChild(makeMenuSeparator());
      frag.appendChild(
        makeMenuItem({
          label: "Copy Path",
          onSelect: () => post({ op: "copy-path", key: item.key, relative: false }),
        })
      );
      frag.appendChild(
        makeMenuItem({
          label: "Copy Relative Path",
          onSelect: () => post({ op: "copy-path", key: item.key, relative: true }),
        })
      );
    } else if (item && item.expandable) {
      // Folder context menu
      frag.appendChild(
        makeMenuItem({
          label: item.expanded ? "Collapse" : "Expand",
          onSelect: () => post({ op: item.expanded ? "collapse" : "expand", key: item.key }),
        })
      );
      frag.appendChild(
        makeMenuItem({
          label: "Expand All in Folder",
          onSelect: () => post({ op: "expand-selected" }),
        })
      );
      frag.appendChild(
        makeMenuItem({
          label: "Collapse All",
          onSelect: () => post({ op: "collapse-all" }),
        })
      );
    } else {
      // Empty tree area context menu
      frag.appendChild(
        makeMenuItem({
          label: "Compact Middle Packages",
          checked: viewState.compact && !viewState.flatten,
          disabled: viewState.flatten,
          onSelect: () => post({ op: "toggle-compact" }),
        })
      );
      frag.appendChild(
        makeMenuItem({
          label: "Flatten Packages",
          checked: viewState.flatten,
          onSelect: () => post({ op: "toggle-flatten" }),
        })
      );
      frag.appendChild(
        makeMenuItem({
          label: "Always Select Opened File",
          checked: viewState.alwaysSelect,
          onSelect: () => post({ op: "toggle-always-select" }),
        })
      );
      frag.appendChild(makeMenuSeparator());
      frag.appendChild(
        makeMenuItem({
          label: "Refresh",
          onSelect: () => post({ op: "refresh" }),
        })
      );
    }

    contextMenu.replaceChildren(frag);
    contextMenu.hidden = false;

    const menuWidth = contextMenu.offsetWidth || 210;
    const menuHeight = contextMenu.offsetHeight || 120;
    const maxX = Math.max(6, window.innerWidth - menuWidth - 6);
    const maxY = Math.max(6, window.innerHeight - menuHeight - 6);
    contextMenu.style.left = `${Math.max(6, Math.min(clientX, maxX))}px`;
    contextMenu.style.top = `${Math.max(6, Math.min(clientY, maxY))}px`;
    contextMenu.style.right = "auto";

    const first = Array.from(contextMenu.querySelectorAll(".menu-item")).find((el) => !el.disabled);
    if (first) first.focus({ preventScroll: true });
  }

  function wireMenuKeyboard(menuEl, onClose) {
    if (!menuEl) return;
    menuEl.addEventListener("keydown", (e) => {
      const enabled = Array.from(menuEl.querySelectorAll(".menu-item")).filter((el) => !el.disabled);
      const idx = enabled.indexOf(document.activeElement);
      if (e.key === "Escape") {
        e.preventDefault();
        onClose(true);
      } else if (e.key === "ArrowDown" && enabled.length) {
        e.preventDefault();
        enabled[(idx + 1 + enabled.length) % enabled.length].focus();
      } else if (e.key === "ArrowUp" && enabled.length) {
        e.preventDefault();
        enabled[(idx - 1 + enabled.length) % enabled.length].focus();
      }
    });
  }

  // Hydrate toolbar icons
  for (const btn of document.querySelectorAll(".icon-btn[data-action]")) {
    const action = btn.dataset.action;
    const svgBody = TOOLBAR_ICONS[action];
    if (svgBody) btn.appendChild(makeSvg(svgBody));
    btn.addEventListener("click", (e) => {
      if (action === "view-options") {
        e.stopPropagation();
        setMenuOpen(optionsMenu.hidden);
        return;
      }
      closeMenu();
      closeContextMenu();
      post({ op: action });
    });
  }

  for (const item of optionsMenu.querySelectorAll(".menu-item[data-menu-op]")) {
    item.addEventListener("click", (e) => {
      e.stopPropagation();
      if (item.disabled) return;
      const op = item.dataset.menuOp;
      closeMenu();
      post({ op });
    });
  }

  wireMenuKeyboard(optionsMenu, (restore) => closeMenu(restore));
  wireMenuKeyboard(contextMenu, () => {
    closeContextMenu();
    if (treeEl && !treeEl.hidden) treeEl.focus({ preventScroll: true });
  });

  // Block default WebKit/browser context menu everywhere and open custom menu in tree area.
  document.addEventListener("contextmenu", (e) => {
    e.preventDefault();
    if (bodyEl && bodyEl.contains(e.target)) {
      const row = e.target.closest(".row");
      const item = row ? itemByKey.get(row.dataset.key) || null : null;
      if (item) {
        selectKey(item.key, true);
      }
      openContextMenu(e.clientX, e.clientY, item);
    } else {
      closeContextMenu();
    }
  });

  document.addEventListener("click", (e) => {
    if (!optionsMenu.hidden && !optionsMenu.contains(e.target) && !optionsBtn.contains(e.target)) {
      closeMenu();
    }
    if (contextMenu && !contextMenu.hidden && !contextMenu.contains(e.target)) {
      closeContextMenu();
    }
  });
  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape") {
      if (!optionsMenu.hidden) closeMenu(true);
      if (contextMenu && !contextMenu.hidden) {
        closeContextMenu();
        if (treeEl && !treeEl.hidden) treeEl.focus({ preventScroll: true });
      }
    }
  });
  if (bodyEl) {
    bodyEl.addEventListener("scroll", () => closeContextMenu(), { passive: true });
  }
  window.addEventListener("blur", () => {
    closeMenu();
    closeContextMenu();
  });
  window.addEventListener("resize", () => {
    closeMenu();
    closeContextMenu();
  });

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

  function setCheck(btn, checked) {
    if (!btn) return;
    btn.setAttribute("aria-checked", checked ? "true" : "false");
    const slot = btn.querySelector(".menu-check");
    if (!slot) return;
    slot.replaceChildren();
    if (checked) slot.appendChild(makeSvg(CHECK_SVG));
  }

  function updateViewOptionsMenu(compact, flatten, alwaysSelect) {
    viewState = { compact, flatten, alwaysSelect };
    setCheck(menuFlatten, flatten);
    setCheck(menuCompact, compact && !flatten);
    setCheck(menuAlwaysSelect, alwaysSelect);
    if (menuCompact) menuCompact.disabled = flatten;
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
    updateViewOptionsMenu(
      Boolean(state.compact),
      Boolean(state.flatten),
      Boolean(state.alwaysSelect)
    );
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
