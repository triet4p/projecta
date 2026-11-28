/* Projecta Documentation Interactive Runtime (zero external dependencies) */

(function () {
  const THEME_KEY = "projecta-docs-theme";

  function preferredTheme() {
    try {
      const saved = localStorage.getItem(THEME_KEY);
      if (saved === "light" || saved === "dark") return saved;
    } catch (_) {}
    return window.matchMedia && window.matchMedia("(prefers-color-scheme: dark)").matches
      ? "dark"
      : "light";
  }

  function applyTheme(theme) {
    document.documentElement.setAttribute("data-theme", theme);
    const btn = document.getElementById("themeToggle");
    if (btn) {
      btn.textContent = theme === "dark" ? "Tối" : "Sáng";
      btn.setAttribute("aria-label", theme === "dark" ? "Chuyển sang nền sáng" : "Chuyển sang nền tối");
      btn.setAttribute("aria-pressed", theme === "dark" ? "true" : "false");
    }
  }

  applyTheme(preferredTheme());

  document.addEventListener("DOMContentLoaded", () => {
    applyTheme(document.documentElement.getAttribute("data-theme") || "light");

    const themeBtn = document.getElementById("themeToggle");
    if (themeBtn) {
      themeBtn.addEventListener("click", () => {
        const next =
          document.documentElement.getAttribute("data-theme") === "dark" ? "light" : "dark";
        try {
          localStorage.setItem(THEME_KEY, next);
        } catch (_) {}
        applyTheme(next);
      });
    }

    // Mobile sidebar drawer with focus trap and Escape handling
    const menuBtn = document.getElementById("menuToggle");
    const sidebar = document.getElementById("siteSidebar");
    function setDrawer(open) {
      if (!sidebar || !menuBtn) return;
      sidebar.classList.toggle("open", open);
      menuBtn.setAttribute("aria-expanded", open ? "true" : "false");
      if (open) {
        const firstLink = sidebar.querySelector("a");
        if (firstLink) firstLink.focus();
      }
    }
    if (menuBtn && sidebar) {
      menuBtn.setAttribute("aria-expanded", "false");
      menuBtn.addEventListener("click", () => {
        setDrawer(!sidebar.classList.contains("open"));
      });
      sidebar.querySelectorAll("a").forEach((a) => {
        a.addEventListener("click", () => setDrawer(false));
      });
      sidebar.addEventListener("keydown", (e) => {
        if (e.key === "Tab" && sidebar.classList.contains("open")) {
          const focusables = Array.from(sidebar.querySelectorAll("a, button"));
          if (!focusables.length) return;
          const first = focusables[0];
          const last = focusables[focusables.length - 1];
          if (e.shiftKey && document.activeElement === first) {
            e.preventDefault();
            last.focus();
          } else if (!e.shiftKey && document.activeElement === last) {
            e.preventDefault();
            first.focus();
          }
        }
      });
    }

    // In-page TOC (H2 only; never displaces Step 1 on narrow screens)
    const tocList = document.getElementById("tocList");
    const content = document.querySelector(".content");
    if (tocList && content) {
      const headings = Array.from(content.querySelectorAll("h2[id]")).slice(0, 12);
      headings.forEach((h) => {
        const li = document.createElement("li");
        const a = document.createElement("a");
        a.href = "#" + h.id;
        a.textContent = h.textContent.trim();
        li.appendChild(a);
        tocList.appendChild(li);
      });

      const firstH2 = headings[0];
      const secondH2 = headings[1];
      if (headings.length >= 4 && secondH2 && !content.querySelector(".mobile-toc")) {
        const details = document.createElement("details");
        details.className = "mobile-toc";
        const summary = document.createElement("summary");
        summary.textContent = `Trong trang này (${headings.length} mục)`;
        const ul = document.createElement("ul");
        headings.forEach((h) => {
          const li = document.createElement("li");
          const a = document.createElement("a");
          a.href = "#" + h.id;
          a.textContent = h.textContent.trim();
          li.appendChild(a);
          ul.appendChild(li);
        });
        details.appendChild(summary);
        details.appendChild(ul);
        if (content.getAttribute("data-page-type") === "task" && secondH2) {
          secondH2.insertAdjacentElement("beforebegin", details);
        } else if (firstH2) {
          firstH2.insertAdjacentElement("beforebegin", details);
        }
      }

      const tocLinks = Array.from(tocList.querySelectorAll("a"));
      function setActiveToc(id) {
        tocLinks.forEach((l) => {
          const match = l.getAttribute("href") === "#" + id;
          l.classList.toggle("active", match);
          if (match) {
            l.setAttribute("aria-current", "true");
          } else {
            l.removeAttribute("aria-current");
          }
        });
      }

      if (window.location.hash) {
        setActiveToc(window.location.hash.slice(1));
      } else if (tocLinks.length) {
        setActiveToc(headings[0].id);
      }

      if (tocLinks.length && "IntersectionObserver" in window) {
        const obs = new IntersectionObserver(
          (entries) => {
            entries.forEach((entry) => {
              if (entry.isIntersecting) {
                setActiveToc(entry.target.id);
              }
            });
          },
          { rootMargin: "-72px 0px -70% 0px", threshold: 0.01 }
        );
        headings.forEach((h) => obs.observe(h));
      }
    }

    // Accessible Tabs with URL state (?surface=...) and Arrow/Home/End navigation
    const tabGroups = Array.from(document.querySelectorAll("[data-tabs]"));
    tabGroups.forEach((group) => {
      const paramName = group.getAttribute("data-tab-param") || "tab";
      const tabs = Array.from(group.querySelectorAll('[role="tab"]'));
      const panels = Array.from(group.querySelectorAll('[role="tabpanel"]'));
      if (!tabs.length || !panels.length) return;

      panels.forEach((p) => {
        const fallback = p.querySelector(".tab-panel-heading");
        if (fallback) fallback.hidden = true;
      });

      function activateTab(tab, updateUrl, moveFocus) {
        const targetId = tab.getAttribute("aria-controls");
        const tabKey = tab.getAttribute("data-tab-key") || "";
        tabs.forEach((t) => {
          const selected = t === tab;
          t.setAttribute("aria-selected", selected ? "true" : "false");
          t.setAttribute("tabindex", selected ? "0" : "-1");
        });
        panels.forEach((p) => {
          p.hidden = p.id !== targetId;
        });
        if (moveFocus) tab.focus();
        if (updateUrl && tabKey && "URLSearchParams" in window) {
          const url = new URL(window.location.href);
          url.searchParams.set(paramName, tabKey);
          window.history.replaceState(null, "", url.toString());
        }
      }

      const params = new URLSearchParams(window.location.search);
      const requested = params.get(paramName);
      const initialTab =
        tabs.find((t) => t.getAttribute("data-tab-key") === requested) ||
        tabs.find((t) => t.getAttribute("aria-selected") === "true") ||
        tabs[0];
      activateTab(initialTab, false, false);

      tabs.forEach((tab, idx) => {
        tab.addEventListener("click", () => activateTab(tab, true, false));
        tab.addEventListener("keydown", (e) => {
          let nextIdx = null;
          if (e.key === "ArrowRight") nextIdx = (idx + 1) % tabs.length;
          else if (e.key === "ArrowLeft") nextIdx = (idx - 1 + tabs.length) % tabs.length;
          else if (e.key === "Home") nextIdx = 0;
          else if (e.key === "End") nextIdx = tabs.length - 1;
          if (nextIdx !== null) {
            e.preventDefault();
            activateTab(tabs[nextIdx], true, true);
          }
        });
      });
    });

    // Global Search Modal (Ctrl+K)
    const modal = document.getElementById("searchModal");
    const searchInput = document.getElementById("globalSearchInput");
    const searchResults = document.getElementById("globalSearchResults");
    const openSearchBtn = document.getElementById("openSearchBtn");
    const closeSearchBtn = document.getElementById("closeSearchBtn");

    function renderSearch(query) {
      if (!searchResults) return;
      const items = window.PROJECTA_SEARCH_INDEX || [];
      const q = (query || "").trim().toLowerCase();
      const filtered = q
        ? items
            .filter(
              (item) =>
                item.title.toLowerCase().includes(q) ||
                item.meta.toLowerCase().includes(q) ||
                item.keywords.toLowerCase().includes(q)
            )
            .slice(0, 25)
        : items.slice(0, 12);

      searchResults.innerHTML = "";
      if (!filtered.length) {
        const empty = document.createElement("div");
        empty.style.padding = "16px";
        empty.style.color = "var(--text-muted)";
        empty.textContent = "Không tìm thấy mục nào khớp từ khóa.";
        searchResults.appendChild(empty);
        return;
      }

      filtered.forEach((item) => {
        const a = document.createElement("a");
        a.className = "search-result-item";
        a.href = item.href;
        const strong = document.createElement("strong");
        strong.textContent = item.title;
        const small = document.createElement("small");
        small.textContent = item.meta;
        a.appendChild(strong);
        a.appendChild(small);
        a.addEventListener("click", () => closeSearch());
        searchResults.appendChild(a);
      });
    }

    function openSearch() {
      if (!modal) return;
      modal.hidden = false;
      renderSearch(searchInput ? searchInput.value : "");
      setTimeout(() => searchInput && searchInput.focus(), 20);
    }

    function closeSearch() {
      if (!modal) return;
      modal.hidden = true;
    }

    if (openSearchBtn) openSearchBtn.addEventListener("click", openSearch);
    if (closeSearchBtn) closeSearchBtn.addEventListener("click", closeSearch);
    if (modal) {
      modal.addEventListener("click", (e) => {
        if (e.target === modal) closeSearch();
      });
    }
    if (searchInput) {
      searchInput.addEventListener("input", () => renderSearch(searchInput.value));
    }
    document.addEventListener("keydown", (e) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        openSearch();
      } else if (e.key === "Escape") {
        closeSearch();
        if (sidebar && sidebar.classList.contains("open")) {
          setDrawer(false);
          if (menuBtn) menuBtn.focus();
        }
      }
    });

    // Reference table row filtering
    const filterInput = document.getElementById("refFilterInput");
    const filterLayer = document.getElementById("refFilterGroup");
    const filterCount = document.getElementById("refFilterCount");
    function applyRefFilter() {
      const rows = Array.from(document.querySelectorAll("[data-ref-row]"));
      if (!rows.length) return;
      const q = (filterInput ? filterInput.value : "").trim().toLowerCase();
      const grp = filterLayer ? filterLayer.value : "all";
      let visible = 0;
      rows.forEach((row) => {
        const hay = (row.getAttribute("data-search") || row.textContent || "").toLowerCase();
        const rowGrp = row.getAttribute("data-group") || "";
        const show = (!q || hay.includes(q)) && (grp === "all" || rowGrp === grp);
        row.hidden = !show;
        row.style.display = show ? "" : "none";
        if (show) visible += 1;
      });
      if (filterCount) {
        filterCount.textContent = `Hiển thị ${visible} / ${rows.length} mục`;
      }
    }
    if (filterInput) filterInput.addEventListener("input", applyRefFilter);
    if (filterLayer) filterLayer.addEventListener("change", applyRefFilter);
    applyRefFilter();
  });
})();
