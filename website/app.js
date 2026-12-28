(() => {
  const RELEASES_LATEST = "https://github.com/Wasay09/Recap/releases/latest";

  // 1) Detect visitor OS so the main download button matches their device immediately.
  function detectOS() {
    const ua = navigator.userAgent || "";
    const platform = (navigator.userAgentData && navigator.userAgentData.platform) || navigator.platform || "";
    const combined = `${platform} ${ua}`.toLowerCase();

    if (combined.includes("win")) {
      return {
        key: "windows",
        label: "Download for Windows",
        meta: "Windows 10/11 installer (.msi / .exe) · Free, no terminal needed",
      };
    }
    if (combined.includes("linux")) {
      return {
        key: "linux",
        label: "Download for Linux",
        meta: "AppImage & .deb packages · Free, no terminal needed",
      };
    }
    if (combined.includes("mac")) {
      return {
        key: "mac-arm",
        label: "Download for macOS",
        meta: "macOS .dmg (Apple Silicon & Intel) · Free, drag to Applications & open",
      };
    }
    return {
      key: null,
      label: "Download Recap Free",
      meta: "Choose macOS, Windows, or Linux below · No terminal needed",
    };
  }

  const detected = detectOS();
  const primaryBtn = document.getElementById("primary-download");
  const primaryLabel = document.getElementById("primary-download-label");
  const primaryMeta = document.getElementById("primary-download-meta");

  if (primaryBtn && primaryLabel && primaryMeta) {
    primaryBtn.href = RELEASES_LATEST;
    primaryLabel.textContent = detected.label;
    primaryMeta.textContent = detected.meta;
  }

  if (detected.key) {
    const matchPill = document.querySelector(`.os-pill[data-os="${detected.key}"]`);
    if (matchPill) matchPill.classList.add("detected");
  }

  // 2) Interactive Recap HUD preview tabs (shows real-looking light glass cards).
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

  // 3) Interactive Minimize ("—") -> Floating Pill preview toggle.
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
