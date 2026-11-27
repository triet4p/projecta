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

    // Mobile sidebar drawer
    const menuBtn = document.getElementById("menuToggle");
    const sidebar = document.querySelector(".sidebar");
    if (menuBtn && sidebar) {
      menuBtn.addEventListener("click", () => {
        sidebar.classList.toggle("open");
      });
      sidebar.querySelectorAll("a").forEach((a) => {
        a.addEventListener("click", () => sidebar.classList.remove("open"));
      });
    }

    // Build On-This-Page TOC
    const tocList = document.getElementById("tocList");
    const content = document.querySelector(".content");
    if (tocList && content) {
      const headings = Array.from(content.querySelectorAll("h2[id], h3[id]"));
      headings.forEach((h) => {
        const li = document.createElement("li");
        const a = document.createElement("a");
        a.href = "#" + h.id;
        a.textContent = h.textContent.trim();
        a.className = h.tagName === "H3" ? "toc-h3" : "toc-h2";
        li.appendChild(a);
        tocList.appendChild(li);
      });

      const tocLinks = Array.from(tocList.querySelectorAll("a"));
      if (tocLinks.length && "IntersectionObserver" in window) {
        const obs = new IntersectionObserver(
          (entries) => {
            entries.forEach((entry) => {
              if (entry.isIntersecting) {
                tocLinks.forEach((l) => l.classList.remove("active"));
                const match = tocLinks.find((l) => l.getAttribute("href") === "#" + entry.target.id);
                if (match) match.classList.add("active");
              }
            });
          },
          { rootMargin: "-70px 0px -70% 0px", threshold: 0.01 }
        );
        headings.forEach((h) => obs.observe(h));
      }
    }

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
