/* Projecta Documentation Interactive Runtime (zero dependencies, relative-path safe for GitHub Pages) */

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
      btn.textContent = theme === "dark" ? "🌙 Tối" : "☀ Sáng";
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

    // Mobile sidebar drawer with accessible state & Escape handling
    const menuBtn = document.getElementById("menuToggle");
    const sidebar = document.querySelector(".sidebar");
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

    // Build On-This-Page TOC (H2 default; H3 only when data-toc-depth="3")
    const tocList = document.getElementById("tocList");
    const content = document.querySelector(".content");
    if (tocList && content) {
      const includeH3 = content.getAttribute("data-toc-depth") === "3";
      const selector = includeH3 ? "h2[id], h3[id]" : "h2[id]";
      const headings = Array.from(content.querySelectorAll(selector));

      headings.forEach((h) => {
        const li = document.createElement("li");
        const a = document.createElement("a");
        a.href = "#" + h.id;
        a.textContent = h.textContent.trim();
        a.className = h.tagName === "H3" ? "toc-h3" : "toc-h2";
        li.appendChild(a);
        tocList.appendChild(li);
      });

      // Narrow-screen disclosure directly under .lead
      const lead = content.querySelector(".lead");
      const h2Only = headings.filter((h) => h.tagName === "H2");
      if (lead && h2Only.length >= 2 && !content.querySelector(".mobile-toc")) {
        const details = document.createElement("details");
        details.className = "mobile-toc";
        const summary = document.createElement("summary");
        summary.textContent = `Trong trang này · ${h2Only.length} mục`;
        const ul = document.createElement("ul");
        h2Only.forEach((h) => {
          const li = document.createElement("li");
          const a = document.createElement("a");
          a.href = "#" + h.id;
          a.textContent = h.textContent.trim();
          li.appendChild(a);
          ul.appendChild(li);
        });
        details.appendChild(summary);
        details.appendChild(ul);
        lead.insertAdjacentElement("afterend", details);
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
          { rootMargin: "-70px 0px -70% 0px", threshold: 0.01 }
        );
        headings.forEach((h) => obs.observe(h));
      }
    }

    // Accessible Tabs with URL state (?surface=<id>) and keyboard navigation
    const tabGroups = Array.from(document.querySelectorAll("[data-tabs]"));
    tabGroups.forEach((group) => {
      const paramName = group.getAttribute("data-tab-param") || "tab";
      const tabs = Array.from(group.querySelectorAll('[role="tab"]'));
      const panels = Array.from(group.querySelectorAll('[role="tabpanel"]'));
      if (!tabs.length || !panels.length) return;

      // Remove fallback headings visually inside enhanced tabpanels while preserving accessible DOM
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
            .slice(0, 40)
        : items.slice(0, 18);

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

    // Local filter bars on api.html and modules.html
    const filterInput = document.getElementById("catalogFilterInput");
    const filterKind = document.getElementById("catalogFilterKind");
    const filterLayer = document.getElementById("catalogFilterLayer");
    const filterCount = document.getElementById("catalogFilterCount");

    function applyCatalogFilter() {
      const cards = Array.from(document.querySelectorAll("[data-filterable]"));
      if (!cards.length) return;
      const q = (filterInput ? filterInput.value : "").trim().toLowerCase();
      const kind = filterKind ? filterKind.value : "all";
      const layer = filterLayer ? filterLayer.value : "all";
      let visible = 0;

      cards.forEach((el) => {
        const hay = (el.getAttribute("data-search") || el.textContent || "").toLowerCase();
        const elKind = el.getAttribute("data-kind") || "";
        const elLayer = el.getAttribute("data-layer") || "";
        const okQ = !q || hay.includes(q);
        const okK = kind === "all" || elKind === kind;
        const okL = layer === "all" || elLayer === layer;
        const show = okQ && okK && okL;
        el.style.display = show ? "" : "none";
        if (show) visible += 1;
      });
      if (filterCount) {
        filterCount.textContent = `Hiển thị ${visible} / ${cards.length} mục`;
      }
    }

    if (filterInput) filterInput.addEventListener("input", applyCatalogFilter);
    if (filterKind) filterKind.addEventListener("change", applyCatalogFilter);
    if (filterLayer) filterLayer.addEventListener("change", applyCatalogFilter);
    applyCatalogFilter();

    // Guided Story Tours
    const tourButtons = Array.from(document.querySelectorAll("[data-tour-btn]"));
    const tourDetail = document.getElementById("tourDetail");
    const TOURS = window.PROJECTA_TOURS || {};

    tourButtons.forEach((btn) => {
      btn.addEventListener("click", () => {
        const id = btn.getAttribute("data-tour-btn");
        const already = btn.classList.contains("active");
        tourButtons.forEach((b) => b.classList.remove("active"));
        document.querySelectorAll(".highlight-item").forEach((el) => {
          el.classList.remove("highlight-item");
        });
        if (already) {
          if (tourDetail) tourDetail.innerHTML = "";
          return;
        }
        btn.classList.add("active");
        const tour = TOURS[id];
        if (!tour) return;
        if (tourDetail) {
          const stepsHtml = tour.steps
            .map(
              (s, i) =>
                `<li><strong>Bước ${i + 1}:</strong> <a href="${s.href}">${s.label}</a> — ${s.note}</li>`
            )
            .join("");
          tourDetail.innerHTML = `<p style="margin:6px 0 8px;">${tour.summary}</p><ol style="margin:0;padding-left:20px;">${stepsHtml}</ol>`;
        }
        (tour.ids || []).forEach((domId) => {
          const target = document.getElementById(domId);
          if (target) target.classList.add("highlight-item");
        });
      });
    });

    // Highlight anchor target on load
    if (window.location.hash) {
      const target = document.getElementById(window.location.hash.slice(1));
      if (target) target.classList.add("highlight-item");
    }
  });
})();
