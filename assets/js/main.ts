// Always set the dark mode immediately on load to prevent flashing.
if (
  localStorage.theme === "dark" ||
  (!("theme" in localStorage) &&
    window.matchMedia("(prefers-color-scheme: dark)").matches)
) {
  document.documentElement.classList.add("dark");
} else {
  document.documentElement.classList.remove("dark");
}

document.addEventListener("DOMContentLoaded", function () {
  setupDarkModeToggle();
  setupMobileMenu();
  setupCodeCopyButtons();
  setupTableOfContents();
});

function setupDarkModeToggle() {
  const localStorageKey = "theme";

  const setDarkMode = (isDarkMode: boolean) => {
    if (isDarkMode) {
      document.documentElement.classList.add("dark");
    } else {
      document.documentElement.classList.remove("dark");
    }

    localStorage[localStorageKey] = isDarkMode ? "dark" : "light";
  }

  if (localStorageKey in localStorage) {
    setDarkMode(localStorage[localStorageKey] === "dark");
  } else {
    setDarkMode(window.matchMedia &&
      window.matchMedia("(prefers-color-scheme: dark)").matches);
  }

  const button = document.getElementById("dark-mode-toggle");

  button.addEventListener("click", () => {
    // Invert the dark mode.
    setDarkMode(localStorage[localStorageKey] !== "dark");
  });
}

function setupMobileMenu() {
  const crossIcon = document.getElementById("mobile-menu_cross-icon");
  const burgerIcon = document.getElementById("mobile-menu_burger-icon");
  const linkContainer = document.getElementById("mobile-menu_container");

  const setVisibility = (isOpen: boolean) =>  {
    if (isOpen) {
      crossIcon.classList.remove("hidden");
      burgerIcon.classList.add("hidden");
      linkContainer.classList.remove("hidden");
    } else {
      crossIcon.classList.add("hidden");
      burgerIcon.classList.remove("hidden");
      linkContainer.classList.add("hidden");
    }
  };

  setVisibility(false);

  crossIcon.addEventListener("click", () => {
    setVisibility(false);
  });

  burgerIcon.addEventListener("click", () => {
    setVisibility(true);
  });
}

function setupCodeCopyButtons() {
  const clipboardIcon = `<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="9" y="9" width="13" height="13" rx="2" ry="2"></rect><path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"></path></svg>`;
  const checkIcon = `<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"></polyline></svg>`;

  const buttons = document.querySelectorAll(".arbgen-code .copy-button");

  buttons.forEach((button) => {
    const block = button.closest(".arbgen-code");
    if (!block) return;

    button.addEventListener("click", async () => {
      const code = block.querySelector("code");
      if (!code) return;

      try {
        const lineContents = code.querySelectorAll(".lc");
        const text = Array.from(lineContents)
          .map((lc) => lc.textContent || "")
          .join("\n");
        await navigator.clipboard.writeText(text);

        button.style.opacity = "0";
        setTimeout(() => {
          button.innerHTML = checkIcon;
          button.classList.add("copied");
          button.setAttribute("aria-label", "Copied!");
          button.setAttribute("title", "Copied!");
          button.style.opacity = "1";
        }, 150);

        setTimeout(() => {
          button.style.opacity = "0";
          setTimeout(() => {
            button.innerHTML = clipboardIcon;
            button.classList.remove("copied");
            button.setAttribute("aria-label", "Copy code to clipboard");
            button.setAttribute("title", "Copy");
            button.style.opacity = "1";
          }, 150);
        }, 1500);
      } catch (err) {
        console.error("Failed to copy code:", err);
      }
    });
  });
}

function setupTableOfContents() {
  const links = Array.from(
    document.querySelectorAll<HTMLElement>("[data-toc-link]"),
  );
  if (links.length === 0) return;

  const ids = [...new Set(links.map((link) => link.dataset.tocLink))];
  const headings = ids
    .map((id) => document.getElementById(id))
    .filter((heading): heading is HTMLElement => heading !== null);

  // A section becomes current once its heading scrolls above this many pixels
  // from the top of the viewport. Kept small so that jumping to a heading
  // doesn't also pass the next heading in a short section.
  const activationLine = 96;

  // A clicked entry stays current until the reader scrolls themselves, since
  // headings near the end of the page can't scroll up to the activation line.
  let pinnedId: string | null = null;

  const setActive = (activeId: string | null) => {
    for (const link of links) {
      if (link.dataset.tocLink === activeId) {
        link.dataset.active = "true";
        link.setAttribute("aria-current", "location");
      } else {
        delete link.dataset.active;
        link.removeAttribute("aria-current");
      }
    }
  };

  const updateActive = () => {
    if (pinnedId !== null) {
      setActive(pinnedId);
      return;
    }

    let activeId: string | null = null;
    for (const heading of headings) {
      if (heading.getBoundingClientRect().top > activationLine) break;
      activeId = heading.id;
    }
    setActive(activeId);
  };

  for (const link of links) {
    if (!(link instanceof HTMLAnchorElement)) continue;
    link.addEventListener("click", () => {
      pinnedId = link.dataset.tocLink ?? null;
      setActive(pinnedId);
    });
  }

  const unpin = () => {
    pinnedId = null;
  };
  for (const event of ["wheel", "touchstart", "keydown", "mousedown"]) {
    window.addEventListener(event, unpin, { passive: true });
  }

  // An IntersectionObserver misses headings that jump straight across the
  // activation line (anchor links, dragging the scrollbar), so recompute on
  // every scroll, at most once per frame.
  let scheduled = false;
  const scheduleUpdate = () => {
    if (scheduled) return;
    scheduled = true;
    requestAnimationFrame(() => {
      scheduled = false;
      updateActive();
    });
  };

  const rail = document.querySelector<HTMLDetailsElement>("[data-toc-rail]");
  if (rail) {
    const closeRail = () => {
      rail.open = false;
    };
    rail
      .querySelectorAll("a")
      .forEach((link) => link.addEventListener("click", closeRail));
    document.addEventListener("click", (event) => {
      if (!rail.contains(event.target as Node)) closeRail();
    });
    document.addEventListener("keydown", (event) => {
      if (event.key === "Escape" && rail.open) {
        closeRail();
        rail.querySelector("summary")?.focus();
      }
    });
  }

  window.addEventListener("scroll", scheduleUpdate, { passive: true });
  window.addEventListener("resize", scheduleUpdate, { passive: true });
  updateActive();
}
