(() => {
  const RELEASE_API = "https://api.github.com/repos/Wasay09/Recap/releases/latest";
  const ACTIONS_URL = "https://github.com/Wasay09/Recap/actions";

  function formatSize(bytes) {
    if (!bytes || bytes <= 0) return "";
    return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
  }

  // Detect visitor OS so the main download button matches their device immediately.
  function detectOS() {
    const ua = navigator.userAgent || "";
    const platform =
      (navigator.userAgentData && navigator.userAgentData.platform) ||
      navigator.platform ||
      "";
    const combined = `${platform} ${ua}`.toLowerCase();

    if (combined.includes("win")) {
      return {
        key: "windows",
        label: "Download for Windows",
        meta: "Windows 10/11 installer (.exe / .msi) · Direct download, no terminal needed",
      };
    }
    if (combined.includes("linux")) {
      return {
        key: "linux",
        label: "Download for Linux",
        meta: "AppImage / .deb package · Direct download, no terminal needed",
      };
    }
    if (combined.includes("mac")) {
      return {
        key: "mac-arm",
        label: "Download for macOS",
        meta: "macOS .dmg (Apple Silicon) · Direct download, drag to Applications & open",
      };
    }
    return {
      key: null,
      label: "Download Recap Free",
      meta: "Choose macOS, Windows, or Linux below · Direct download",
    };
  }

  function matchAssets(assets) {
    const find = (pred) => assets.find((a) => pred((a.name || "").toLowerCase())) || null;
    const universalDmg = find((n) => n.endsWith(".dmg") && n.includes("universal"));
    return {
      "mac-arm":
        find((n) => n.endsWith(".dmg") && (n.includes("aarch64") || n.includes("arm64"))) ||
        universalDmg,
      "mac-intel":
        find((n) => n.endsWith(".dmg") && (n.includes("x64") || n.includes("x86_64"))) ||
        universalDmg,
      windows:
        find((n) => n.endsWith(".exe") && n.includes("setup")) ||
        find((n) => n.endsWith(".msi")) ||
        find((n) => n.endsWith(".exe")),
      linux: find((n) => n.endsWith(".appimage")) || find((n) => n.endsWith(".deb")),
    };
  }

  function triggerDirectDownload(url, filename) {
    const a = document.createElement("a");
    a.href = url;
    if (filename) a.download = filename;
    a.rel = "noopener noreferrer";
    document.body.appendChild(a);
    a.click();
    a.remove();
  }

  const detected = detectOS();
  const primaryBtn = document.getElementById("primary-download");
  const bottomBtn = document.getElementById("bottom-download");
  const primaryLabel = document.getElementById("primary-download-label");
  const primaryMeta = document.getElementById("primary-download-meta");
  const statusEl = document.getElementById("download-status");
  const versionChip = document.querySelector(".version-chip");
  const osPills = document.querySelectorAll(".os-pill");

  let assetMap = {};
  let releaseReady = false;
  let releaseLoading = true;

  if (primaryLabel && primaryMeta) {
    primaryLabel.textContent = detected.label;
    primaryMeta.textContent = detected.meta;
  }

  if (detected.key) {
    const matchPill = document.querySelector(`.os-pill[data-os="${detected.key}"]`);
    if (matchPill) matchPill.classList.add("detected");
  }

  function showStatus(html, isReady = false) {
    if (!statusEl) return;
    statusEl.innerHTML = html;
    statusEl.classList.toggle("ready", isReady);
    statusEl.hidden = false;
  }

  function handleDownloadClick(e, osKey) {
    e.preventDefault();
    const key = osKey || detected.key || "mac-arm";
    const asset = assetMap[key];

    if (asset && asset.browser_download_url) {
      triggerDirectDownload(asset.browser_download_url, asset.name);
      const sz = formatSize(asset.size);
      showStatus(
        `Downloading <strong>${asset.name}</strong>${sz ? ` (${sz})` : ""} directly to your device…`,
        true
      );
      return;
    }

    if (releaseLoading) {
      showStatus("Checking for the latest installer build — try again in a second.");
      return;
    }

    if (releaseReady) {
      showStatus(
        "That platform installer is still finishing its build. Try another option or check back shortly."
      );
      return;
    }

    showStatus(
      `Installers are being built automatically right now (usually ~10 minutes). Check back in a moment or view <a href="${ACTIONS_URL}" target="_blank" rel="noopener noreferrer">build status</a>.`
    );
  }

  async function loadLatestRelease() {
    try {
      const resp = await fetch(RELEASE_API, {
        headers: { Accept: "application/vnd.github+json" },
      });
      if (!resp.ok) {
        releaseReady = false;
        releaseLoading = false;
        return;
      }
      const data = await resp.json();
      const assets = Array.isArray(data.assets) ? data.assets : [];
      if (data.tag_name && versionChip) {
        versionChip.textContent = data.tag_name;
      }

      assetMap = matchAssets(assets);
      releaseReady = Object.values(assetMap).some(Boolean);
      releaseLoading = false;

      // Wire direct binary URLs straight onto every pill & primary button
      osPills.forEach((pill) => {
        const key = pill.dataset.os;
        const asset = assetMap[key];
        if (asset && asset.browser_download_url) {
          pill.href = asset.browser_download_url;
          pill.setAttribute("download", asset.name);
          const sz = formatSize(asset.size);
          if (sz && !pill.textContent.includes("MB")) {
            pill.textContent = `${pill.textContent.trim()} · ${sz}`;
          }
        } else {
          pill.classList.add("unavailable");
        }
      });

      const primaryAsset = detected.key ? assetMap[detected.key] : null;
      if (primaryAsset && primaryAsset.browser_download_url) {
        if (primaryBtn) {
          primaryBtn.href = primaryAsset.browser_download_url;
          primaryBtn.setAttribute("download", primaryAsset.name);
        }
        if (bottomBtn) {
          bottomBtn.href = primaryAsset.browser_download_url;
          bottomBtn.setAttribute("download", primaryAsset.name);
        }
        if (primaryMeta) {
          const sz = formatSize(primaryAsset.size);
          primaryMeta.textContent = `${primaryAsset.name}${sz ? ` · ${sz}` : ""} · Direct download, no terminal needed`;
        }
      }
    } catch {
      releaseLoading = false;
    }
  }

  if (primaryBtn) {
    primaryBtn.addEventListener("click", (e) => handleDownloadClick(e, detected.key));
  }
  if (bottomBtn) {
    bottomBtn.addEventListener("click", (e) => handleDownloadClick(e, detected.key));
  }
  osPills.forEach((pill) => {
    pill.addEventListener("click", (e) => handleDownloadClick(e, pill.dataset.os));
  });

  void loadLatestRelease();

  // Interactive Recap HUD preview tabs (shows real-looking light glass cards).
  const TAB_CONTENT = {
    brief: `
      <div class="hud-headline">
        <div class="hud-headline-label">What You Missed</div>
        <p>1 urgent blocker needs your call before standup, 1 budget sign-off is waiting in Outlook, and design froze v2 specs.</p>
      </div>
      <div class="hud-card critical">
        <div class="hud-card-meta">
          <span class="chip teams">Teams</span>
          <span>Maya Patel · 23m ago</span>
        </div>
        <div class="hud-card-title">Payments webhook timeout blocking staging QA</div>
        <div class="hud-card-body">Checkout retries are hitting 504 on staging. Hold QA sign-off by 24h?</div>
      </div>
      <div class="hud-card high">
        <div class="hud-card-meta">
          <span class="chip outlook">Outlook</span>
          <span>Daniel Brooks · 1h ago</span>
        </div>
        <div class="hud-card-title">Vendor SOW amendment due by noon</div>
        <div class="hud-card-body">Finance asked to approve the $14,200 analytics extension before billing cutoff.</div>
      </div>
    `,
    attention: `
      <div class="hud-card critical">
        <div class="hud-card-meta">
          <span class="chip teams">Teams</span>
          <span>Maya Patel · @mention</span>
        </div>
        <div class="hud-card-title">Payments webhook timeout blocking staging QA</div>
        <div class="hud-card-body">Backend is waiting on your go/no-go decision before tomorrow's release cut.</div>
      </div>
      <div class="hud-card high">
        <div class="hud-card-meta">
          <span class="chip outlook">Outlook</span>
          <span>Daniel Brooks · 1h ago</span>
        </div>
        <div class="hud-card-title">Vendor SOW amendment needs approval by 12:00 PM</div>
        <div class="hud-card-body">Confirm the revised contractor extension so reporting delivery doesn't slip.</div>
      </div>
    `,
    key_points: `
      <div class="hud-card">
        <div class="hud-card-meta">
          <span class="chip teams">Teams</span>
          <span>Elena Torres · 4h ago</span>
        </div>
        <div class="hud-card-title">Design froze v2 dashboard empty states</div>
        <div class="hud-card-body">Final Figma specs handed to frontend. Zero design blockers left for Sprint 14.</div>
      </div>
      <div class="hud-card">
        <div class="hud-card-meta">
          <span class="chip outlook">Outlook</span>
          <span>Samir Haddad · 6h ago</span>
        </div>
        <div class="hud-card-title">Migration window confirmed for Saturday 02:00 UTC</div>
        <div class="hud-card-body">Two engineers assigned on standby and runbook finalized in SharePoint.</div>
      </div>
    `,
  };

  const tabPanel = document.getElementById("hud-tab-panel");
  const tabs = document.querySelectorAll(".hud-tab");

  function renderTab(key) {
    if (!tabPanel || !TAB_CONTENT[key]) return;
    tabPanel.innerHTML = TAB_CONTENT[key];
    tabs.forEach((btn) => {
      const isActive = btn.dataset.tab === key;
      btn.classList.toggle("active", isActive);
      btn.setAttribute("aria-selected", String(isActive));
    });
  }

  tabs.forEach((btn) => {
    btn.addEventListener("click", () => renderTab(btn.dataset.tab));
  });
  renderTab("brief");

  // Interactive Minimize ("—") -> Floating Pill preview toggle.
  const hudWindow = document.getElementById("hud-preview");
  const pillPreview = document.getElementById("pill-preview");
  const minBtn = document.getElementById("demo-minimize");

  if (hudWindow && pillPreview && minBtn) {
    minBtn.addEventListener("click", () => {
      hudWindow.hidden = true;
      pillPreview.hidden = false;
    });
    pillPreview.addEventListener("click", () => {
      pillPreview.hidden = true;
      hudWindow.hidden = false;
    });
  }
})();
