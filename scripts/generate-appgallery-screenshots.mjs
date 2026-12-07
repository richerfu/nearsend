#!/usr/bin/env node
/**
 * NearSend AppGallery Promotional Poster Generator
 * Mirrors NearSend's real GPUI light-theme UI across Phone, Tablet, and PC (2-in-1).
 * Outputs 15 exact-dimension PNGs:
 *   - Phone: 5 x 1080x1920 (9:16)
 *   - Pad:   5 x 1920x1280 (3:2)
 *   - PC:    5 x 1920x1080 (16:9)
 */
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execFileSync } from "node:child_process";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(__dirname, "..");
const ICONS_DIR = path.join(REPO_ROOT, "assets/icons");
const OUT_ROOT = path.join(REPO_ROOT, "docs/design/screenshots");
const CHROME =
  process.env.CHROME_PATH ||
  "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome";

const TMP_HTML = fs.mkdtempSync(path.join(os.tmpdir(), "nearsend-posters-"));
for (const dir of ["phone", "pad", "pc"]) {
  fs.mkdirSync(path.join(OUT_ROOT, dir), { recursive: true });
}

// ============================================================================
// Real SVG Loader (reads directly from assets/icons/*.svg used by GPUI)
// ============================================================================

const svgCache = new Map();

function loadRawSvg(fileName) {
  if (!svgCache.has(fileName)) {
    const fullPath = path.join(ICONS_DIR, fileName);
    svgCache.set(fileName, fs.readFileSync(fullPath, "utf8").trim());
  }
  return svgCache.get(fileName);
}

function appIcon(name, size = 18, color = "currentColor", extraStyle = "") {
  const raw = loadRawSvg(`${name}.svg`);
  const inner = raw
    .replace(/^<svg[^>]*>/i, "")
    .replace(/<\/svg>$/i, "")
    .trim();
  const vbMatch = raw.match(/viewBox="([^"]+)"/i);
  const viewBox = vbMatch ? vbMatch[1] : "0 0 24 24";
  return `<svg width="${size}" height="${size}" viewBox="${viewBox}" fill="none" stroke="${color}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" style="flex-shrink:0;display:block;${extraStyle}">${inner}</svg>`;
}

function brandLogo(size = 24, color = "#3f8336", rotateDeg = 0) {
  const raw = loadRawSvg("logo.svg");
  const tinted = raw.replaceAll("#4CA041", color);
  const inner = tinted
    .replace(/^<svg[^>]*>/i, "")
    .replace(/<\/svg>$/i, "")
    .trim();
  const rot = rotateDeg ? `transform:rotate(${rotateDeg}deg);` : "";
  return `<svg width="${size}" height="${size}" viewBox="0 0 100 100" fill="none" style="flex-shrink:0;display:block;${rot}">${inner}</svg>`;
}

function appIconTile(size = 44, radius = 12, glyphSize = 26) {
  return `<div style="width:${size}px;height:${size}px;border-radius:${radius}px;background:linear-gradient(180deg,#f9fafb 0%,#f2f6f2 55%,#eaf2ea 100%);border:1px solid #d5dfd5;box-shadow:inset 0 1px 0 #fff,0 1px 2px rgba(10,16,10,.06);display:flex;align-items:center;justify-content:center;flex-shrink:0;">
    ${brandLogo(glyphSize, "#3f8336", 0)}
  </div>`;
}

// ============================================================================
// Realistic Sample Data (mirrors NearSend's runtime state)
// ============================================================================

const DEVICE_ALIAS = "清爽的苹果";
const DEVICE_IP = "192.168.31.108";
const DEVICE_PORT = "53317";
const DEVICE_ID_TAG = "#108";
const SAVE_DIR = "/Documents/NearSend";
const SHARE_URL = `https://${DEVICE_IP}:${DEVICE_PORT}/share/k8m2x9`;
const SHARE_PIN = "284619";

const SELECTED_FILES = [
  { name: "产品设计规范.pdf", size: "3.2 MB", icon: "file" },
  { name: "发布会演示.pptx", size: "14.8 MB", icon: "file" },
  { name: "会议纪要.txt", size: "620.0 KB", icon: "book-open" },
];

const NEARBY_DEVICES = [
  {
    name: "MateBook Pro",
    icon: "monitor",
    protocol: "LAN • HTTPS",
    tag: "#102",
    model: "OpenHarmony",
    favorite: true,
  },
  {
    name: "MatePad Air",
    icon: "smartphone",
    protocol: "LAN • HTTPS",
    tag: "#115",
    model: "OpenHarmony",
    favorite: true,
  },
  {
    name: "MacBook Studio",
    icon: "monitor",
    protocol: "LAN • HTTP",
    tag: "#86",
    model: "macOS",
    favorite: false,
  },
];

// Deterministic QR-style 29x29 matrix (version 3 geometry: 3 finder patterns, timing lines, alignment pattern)
function buildQrSvg(sizePx = 160) {
  const n = 29;
  const grid = Array.from({ length: n }, () => Array(n).fill(false));
  const reserved = Array.from({ length: n }, () => Array(n).fill(false));

  const setFinder = (ox, oy) => {
    for (let dy = -1; dy <= 7; dy++) {
      for (let dx = -1; dx <= 7; dx++) {
        const x = ox + dx;
        const y = oy + dy;
        if (x < 0 || y < 0 || x >= n || y >= n) continue;
        reserved[y][x] = true;
        const inOuter = dx >= 0 && dx <= 6 && dy >= 0 && dy <= 6;
        const onRing = dx === 0 || dx === 6 || dy === 0 || dy === 6;
        const inCore = dx >= 2 && dx <= 4 && dy >= 2 && dy <= 4;
        grid[y][x] = inOuter && (onRing || inCore);
      }
    }
  };
  setFinder(0, 0);
  setFinder(n - 7, 0);
  setFinder(0, n - 7);

  // Timing patterns
  for (let i = 8; i < n - 8; i++) {
    reserved[6][i] = true;
    reserved[i][6] = true;
    grid[6][i] = i % 2 === 0;
    grid[i][6] = i % 2 === 0;
  }

  // Alignment pattern at (22, 22)
  for (let dy = -2; dy <= 2; dy++) {
    for (let dx = -2; dx <= 2; dx++) {
      const x = 22 + dx;
      const y = 22 + dy;
      reserved[y][x] = true;
      const dist = Math.max(Math.abs(dx), Math.abs(dy));
      grid[y][x] = dist === 0 || dist === 2;
    }
  }

  // Deterministic pseudo-random data bits
  let seed = 0x51a7c3d9;
  for (let y = 0; y < n; y++) {
    for (let x = 0; x < n; x++) {
      if (reserved[y][x]) continue;
      seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0;
      grid[y][x] = (seed >>> 29) < 4;
    }
  }

  const rects = [];
  for (let y = 0; y < n; y++) {
    for (let x = 0; x < n; x++) {
      if (grid[y][x]) {
        rects.push(`<rect x="${x}" y="${y}" width="1" height="1"/>`);
      }
    }
  }
  return `<svg width="${sizePx}" height="${sizePx}" viewBox="0 0 ${n} ${n}" shape-rendering="crispEdges" style="display:block;">
    <rect width="${n}" height="${n}" fill="#ffffff"/>
    <g fill="#0a0a0a">${rects.join("")}</g>
  </svg>`;
}

// ============================================================================
// Shared NearSend UI Primitives (100% faithful to src/ui/)
// ============================================================================

function switchControl(on = false) {
  return `<div class="ns-switch ${on ? "on" : ""}"><div class="ns-switch-thumb"></div></div>`;
}

function progressBar(percent, color = "var(--primary)") {
  return `<div class="ns-progress"><div class="ns-progress-fill" style="width:${percent}%;background:${color};"></div></div>`;
}

function phoneStatusBar() {
  return `<div class="phone-status">
    <span class="st-time">09:41</span>
    <div class="st-pill"></div>
    <div class="st-right">
      ${appIcon("wifi", 14, "#0a0a0a")}
      <div class="st-bat"><div class="st-bat-fill"></div></div>
    </div>
  </div>`;
}

function padStatusBar() {
  return `<div class="pad-status">
    <span>09:41</span>
    <div class="st-right">
      ${appIcon("wifi", 13, "#0a0a0a")}
      <span>100%</span>
      <div class="st-bat"><div class="st-bat-fill"></div></div>
    </div>
  </div>`;
}

function phoneBottomNav(activeTab, hasSelectedDot = false) {
  const tabs = [
    { id: "receive", label: "接收", icon: "wifi" },
    { id: "send", label: "发送", icon: "send-horizontal" },
    { id: "settings", label: "设置", icon: "settings" },
  ];
  return `<div class="phone-bottom">
    <div class="phone-tabs">
      ${tabs
        .map((t) => {
          const active = t.id === activeTab;
          const color = active ? "var(--primary)" : "var(--muted-fg)";
          const dot =
            t.id === "send" && hasSelectedDot
              ? `<span class="tab-dot"></span>`
              : "";
          return `<div class="phone-tab ${active ? "active" : ""}">
            <div class="phone-tab-pill ${active ? "active" : ""}">
              ${appIcon(t.icon, 16, color)}
              ${dot}
            </div>
            <span>${t.label}</span>
          </div>`;
        })
        .join("")}
    </div>
    <div class="phone-home-bar"></div>
  </div>`;
}

function phoneHomeIndicatorOnly() {
  return `<div class="phone-home-only"><div class="phone-home-bar"></div></div>`;
}

function pcSystemTitlebar() {
  return `<div class="pc-sys-titlebar">
    <div class="pc-sys-icon">${brandLogo(18, "#3f8336", 0)}</div>
    <div class="pc-sys-controls">
      <div class="pc-sys-btn"><svg width="11" height="11" viewBox="0 0 12 12" fill="none" stroke="#30343a" stroke-width="1.3" stroke-linecap="round"><path d="M2.5 5V2.5H5"/><path d="M9.5 7V9.5H7"/></svg></div>
      <div class="pc-sys-btn"><svg width="11" height="11" viewBox="0 0 12 12"><line x1="2.2" y1="6" x2="9.8" y2="6" stroke="#30343a" stroke-width="1.3" stroke-linecap="round"/></svg></div>
      <div class="pc-sys-btn"><svg width="11" height="11" viewBox="0 0 12 12"><line x1="2.6" y1="2.6" x2="9.4" y2="9.4" stroke="#30343a" stroke-width="1.3" stroke-linecap="round"/><line x1="9.4" y1="2.6" x2="2.6" y2="9.4" stroke="#30343a" stroke-width="1.3" stroke-linecap="round"/></svg></div>
    </div>
  </div>`;
}

function renderSidebar(activeTab, isPc, selectedCount = 0) {
  const items = [
    { id: "receive", label: "接收", icon: "wifi" },
    { id: "send", label: "发送", icon: "send-horizontal" },
    { id: "settings", label: "设置", icon: "settings" },
  ];
  return `<aside class="sidebar ${isPc ? "pc" : "pad"}">
    <div class="sb-top">
      ${brandLogo(isPc ? 24 : 26, "#3f8336", 0)}
      <span class="sb-brand">NearSend</span>
      <div class="sb-toggle">${appIcon("panel-left", 15, "var(--muted-fg)")}</div>
    </div>
    <nav class="sb-nav">
      ${items
        .map((it) => {
          const active = it.id === activeTab;
          const color = active ? "var(--primary)" : "var(--muted-fg)";
          const countPill =
            it.id === "send" && selectedCount > 0
              ? `<span class="sb-count">${selectedCount}</span>`
              : "";
          return `<div class="sb-item ${active ? "active" : ""}">
            ${appIcon(it.icon, 16, color)}
            <span class="sb-label">${it.label}</span>
            ${countPill}
          </div>`;
        })
        .join("")}
    </nav>
    <div class="sb-foot">
      <div class="sb-status">
        <span class="dot-primary"></span>
        <span>正在接收</span>
      </div>
      <span class="sb-id-pill">${DEVICE_ID_TAG}</span>
    </div>
  </aside>`;
}

function renderTabHeader(title, metaHtml, trailingHtml, isPc) {
  return `<header class="tab-header ${isPc ? "pc" : ""}">
    <div class="tab-header-left">
      <span class="tab-title">${title}</span>
      ${metaHtml || ""}
    </div>
    <div class="tab-header-right">
      ${trailingHtml || ""}
    </div>
  </header>`;
}

function renderPageHeader(title, trailingHtml, isPc) {
  return `<header class="page-header ${isPc ? "pc" : ""}">
    <div class="ghost-circle">${appIcon("arrow-left", 17, "#0a0a0a")}</div>
    <div class="page-header-title">${title}</div>
    <div class="tab-header-right">
      ${trailingHtml || ""}
    </div>
  </header>`;
}

function renderDeviceCard(dev, isPc) {
  const heartColor = dev.favorite ? "var(--danger)" : "var(--muted-fg)";
  return `<div class="device-card ${isPc ? "pc" : ""}">
    <div class="device-icon-box">${appIcon(dev.icon, 18, "#0a0a0a")}</div>
    <div class="device-info">
      <div class="device-name">${dev.name}</div>
      <div class="device-badges">
        <span class="dev-badge proto">${dev.protocol}</span>
        <span class="dev-badge">${dev.tag}</span>
        <span class="dev-badge">${dev.model}</span>
      </div>
    </div>
    <div class="device-fav">${appIcon("heart", 16, heartColor)}</div>
  </div>`;
}

function renderSendActionButtons() {
  return `<div class="circle-actions">
    <div class="circle-btn">${appIcon("refresh", 15, "#0a0a0a")}</div>
    <div class="circle-btn">${appIcon("target", 15, "#0a0a0a")}</div>
    <div class="circle-btn">${appIcon("heart", 15, "#0a0a0a")}</div>
    <div class="circle-btn">${appIcon("settings", 15, "#0a0a0a")}</div>
  </div>`;
}

function renderQuickSaveCard(isPc, wide = false) {
  return `<div class="card ${wide ? "p18" : "p16"}">
    <div class="card-head">
      <span class="card-title">自动保存</span>
      <span class="pill-muted">仅收藏夹</span>
    </div>
    <div class="qs-track ${isPc ? "pc" : ""}">
      <div class="qs-seg">关</div>
      <div class="qs-seg active">收藏夹</div>
      <div class="qs-seg">开</div>
    </div>
    <div class="card-caption">自动接收收藏夹中可信设备发送的内容。</div>
  </div>`;
}

function renderServiceInfoCard() {
  const rows = [
    ["设备别名", DEVICE_ALIAS],
    ["本机 IP", DEVICE_IP],
    ["监听端口", DEVICE_PORT],
    ["保存目录", SAVE_DIR],
  ];
  return `<div class="card p18">
    <div class="card-head">
      <span class="card-title">本机服务信息</span>
      <span class="pill-primary">HTTPS</span>
    </div>
    <div class="kv-list">
      ${rows
        .map(
          ([k, v], i) => `<div class="kv-row ${i === rows.length - 1 ? "last" : ""}">
            <span class="kv-k">${k}</span>
            <span class="kv-v">${v}</span>
          </div>`,
        )
        .join("")}
    </div>
  </div>`;
}

function renderSelectedFilesCard(twoColumn) {
  const preview = twoColumn
    ? `<div class="sel-file-rows">
        ${SELECTED_FILES.map(
          (f) => `<div class="sel-file-row">
            ${appIcon(f.icon, 13, "var(--primary)")}
            <span class="sel-file-name">${f.name}</span>
            <span class="sel-file-size">${f.size}</span>
          </div>`,
        ).join("")}
      </div>`
    : `<div class="sel-file-chips">
        ${SELECTED_FILES.map(
          (f) => `<div class="sel-file-chip">
            ${appIcon(f.icon, 13, "var(--primary)")}
            <span>${f.name}</span>
          </div>`,
        ).join("")}
      </div>`;

  return `<div class="card p14">
    <div class="sel-head">
      <div class="sel-meta">
        <div class="card-title">已选择 ${SELECTED_FILES.length} 个文件</div>
        <div class="muted-xs">总大小 18.6 MB</div>
      </div>
      <div class="clear-x">${appIcon("x", 16, "var(--muted-fg)")}</div>
    </div>
    ${preview}
    <div class="sel-footer">
      <div class="btn outline sm">${appIcon("qr-code", 13, "#0a0a0a")}<span>链接</span></div>
      <div class="sel-footer-right">
        <div class="btn ghost sm">编辑</div>
        <div class="btn primary sm">${appIcon("plus", 14, "#ffffff")}<span>添加</span></div>
      </div>
    </div>
  </div>`;
}

function renderContentTiles(twoColumn, supportsFolder) {
  const tiles = [
    { icon: "file", label: "文件" },
    ...(supportsFolder ? [{ icon: "folder", label: "文件夹" }] : []),
    { icon: "book-open", label: "文本" },
    { icon: "copy", label: "剪贴板" },
  ];

  const tileHtml = (t, compact) => `<div class="content-tile ${compact ? "compact" : ""}">
    <div class="tile-icon-box">${appIcon(t.icon, 16, "var(--primary)")}</div>
    <span class="tile-label">${t.label}</span>
  </div>`;

  if (twoColumn) {
    return `<div class="tile-grid-2x2">
      <div class="tile-row">${tileHtml(tiles[0], true)}${tileHtml(tiles[1], true)}</div>
      <div class="tile-row">${tileHtml(tiles[2], true)}${tileHtml(tiles[3], true)}</div>
    </div>`;
  }
  return `<div class="tile-row-h">${tiles.map((t) => tileHtml(t, false)).join("")}</div>`;
}

function renderSettingsRowValue(label, value, isLast = false, isPc = false) {
  return `<div class="set-row ${isLast ? "last" : ""} ${isPc ? "pc" : ""}">
    <span class="set-label">${label}</span>
    <span class="set-val">${value}</span>
    ${appIcon("chevron-right", 15, "var(--muted-fg)")}
  </div>`;
}

function renderSettingsRowBool(label, checked, isLast = false, isPc = false) {
  return `<div class="set-row ${isLast ? "last" : ""} ${isPc ? "pc" : ""}">
    <span class="set-label">${label}</span>
    ${switchControl(checked)}
  </div>`;
}

function renderSettingsRowNav(label, isLast = false, isPc = false) {
  return `<div class="set-row ${isLast ? "last" : ""} ${isPc ? "pc" : ""}">
    <span class="set-label">${label}</span>
    ${appIcon("chevron-right", 15, "var(--muted-fg)")}
  </div>`;
}

function renderSettingsSection(title, rowsHtml) {
  return `<div class="set-sec">
    <div class="set-sec-title">${title}</div>
    <div class="card set-card">${rowsHtml}</div>
  </div>`;
}

function renderServerControlRow(isPc) {
  return `<div class="set-row ${isPc ? "pc" : ""}">
    <span class="set-label">服务器</span>
    <span class="set-val">运行中</span>
    <div class="server-acts">
      <div class="server-act-btn">${appIcon("refresh", 15, "#0a0a0a")}</div>
      <div class="server-act-btn">${appIcon("pause", 15, "#0a0a0a")}</div>
    </div>
  </div>`;
}

// ============================================================================
// Inner Screen Renderers: Phone (390x790)
// ============================================================================

function renderPhoneScreen(num) {
  if (num === 1) {
    // 01 Receive Home
    const statusBadge = `<span class="status-pill"><span class="dot-primary"></span>正在接收</span>`;
    const actions = `<div class="circle-actions">
      <div class="circle-btn">${appIcon("history", 15, "#0a0a0a")}</div>
      <div class="circle-btn">${appIcon("info", 15, "#0a0a0a")}</div>
    </div>`;
    return `<div class="app-screen">
      ${phoneStatusBar()}
      ${renderTabHeader("接收", statusBadge, actions, false)}
      <div class="app-canvas">
        <div class="phone-body">
          <div class="card hero-card">
            <div class="hero-logo-wrap">${brandLogo(138, "#3f8336", 18)}</div>
            <div class="hero-alias">${DEVICE_ALIAS}</div>
            <div class="hero-badges">
              <span class="id-pill-lg">${DEVICE_ID_TAG}</span>
              <span class="endpoint-pill">${DEVICE_IP}:${DEVICE_PORT}</span>
            </div>
            <div class="hero-caption">同一局域网下的设备可发现并向本机发送文件或文本</div>
          </div>
          ${renderQuickSaveCard(false, false)}
        </div>
      </div>
      ${phoneBottomNav("receive", false)}
    </div>`;
  }

  if (num === 2) {
    // 02 Send Tab (Phone: NO folder tile — strictly 3 tiles)
    const modeBadge = `<span class="pill-muted">单接收者</span>`;
    return `<div class="app-screen">
      ${phoneStatusBar()}
      ${renderTabHeader("发送", modeBadge, "", false)}
      <div class="app-canvas">
        <div class="phone-body compact-gap">
          <div class="sec-block">
            <div class="sec-heading">选择</div>
            ${renderContentTiles(false, false)}
          </div>
          ${renderSelectedFilesCard(false)}
          <div class="sec-block">
            <div class="sec-head-row">
              <div class="sec-heading">附近的设备</div>
              ${renderSendActionButtons()}
            </div>
            <div class="device-list">
              ${NEARBY_DEVICES.map((d) => renderDeviceCard(d, false)).join("")}
            </div>
          </div>
        </div>
      </div>
      ${phoneBottomNav("send", true)}
    </div>`;
  }

  if (num === 3) {
    // 03 Real-time Receive Incoming Transfer (full-window route)
    return `<div class="app-screen">
      ${phoneStatusBar()}
      ${renderPageHeader("接收传输", "", false)}
      <div class="app-canvas">
        <div class="transfer-wrap phone">
          <div class="transfer-hero-circle">${appIcon("loader", 28, "var(--primary)", "transform:rotate(38deg);")}</div>
          <div class="transfer-sender">MateBook Pro</div>
          <div class="transfer-tags">
            <span class="sender-tag">#42</span>
            <span class="sender-tag">OpenHarmony</span>
          </div>
          <div class="card p16 transfer-card">
            <div class="transfer-card-head">
              <div class="transfer-mini-icon">${appIcon("loader", 17, "var(--primary)", "transform:rotate(115deg);")}</div>
              <div class="transfer-head-text">
                <div class="transfer-status-title">正在接收</div>
                <div class="transfer-status-cap">14.2 MB / 18.6 MB · 76% · 46.8 MB/s</div>
              </div>
            </div>
            <div class="transfer-subtitle">发送给你 3 个文件</div>
            <div class="overall-prog">
              <div class="overall-prog-row">
                <span class="muted-xs">总进度</span>
                <span class="prog-pct">76%</span>
              </div>
              ${progressBar(76)}
            </div>
            <div class="file-progress-list">
              <div class="rx-file-row">
                <div class="rx-file-top">
                  <div class="rx-check">${appIcon("check", 12, "var(--primary)")}</div>
                  ${appIcon("file", 16, "var(--muted-fg)")}
                  <div class="rx-file-info">
                    <div class="rx-file-name">产品设计规范.pdf</div>
                    <div class="rx-file-meta muted">已保存</div>
                  </div>
                </div>
              </div>
              <div class="rx-file-row">
                <div class="rx-file-top">
                  <div class="rx-check">${appIcon("loader", 12, "var(--primary)", "transform:rotate(50deg);")}</div>
                  ${appIcon("file", 16, "var(--muted-fg)")}
                  <div class="rx-file-info">
                    <div class="rx-file-name">发布会演示.pptx</div>
                    <div class="rx-file-meta active">10.4 MB / 14.8 MB · 46.8 MB/s</div>
                  </div>
                </div>
                <div class="rx-file-bar">${progressBar(70)}</div>
              </div>
              <div class="rx-file-row">
                <div class="rx-file-top">
                  <div class="rx-check">${appIcon("check", 12, "var(--primary)")}</div>
                  ${appIcon("book-open", 16, "var(--muted-fg)")}
                  <div class="rx-file-info">
                    <div class="rx-file-name">会议纪要.txt</div>
                    <div class="rx-file-meta muted">620.0 KB</div>
                  </div>
                </div>
              </div>
            </div>
          </div>
        </div>
      </div>
      <div class="bottom-action-bar">
        <div class="bottom-bar-inner">
          <div class="btn outline full">取消接收</div>
        </div>
      </div>
      ${phoneHomeIndicatorOnly()}
    </div>`;
  }

  if (num === 4) {
    // 04 Web Link Share & QR Code (full-window route)
    const refreshBtn = `<div class="ghost-circle">${appIcon("refresh", 16, "#0a0a0a")}</div>`;
    return `<div class="app-screen">
      ${phoneStatusBar()}
      ${renderPageHeader("分享链接", refreshBtn, false)}
      <div class="app-canvas">
        <div class="phone-body compact-gap web-phone">
          <div class="card p14 qr-card">
            <div class="card-head">
              <span class="card-title">浏览器扫码下载</span>
              <span class="pill-primary">HTTPS</span>
            </div>
            <div class="qr-stage">
              <div class="qr-frame">${buildQrSvg(124)}</div>
            </div>
            <div class="qr-url">${SHARE_URL}</div>
            <div class="qr-pin-pill">访问 PIN：${SHARE_PIN}</div>
          </div>
          <div class="card p14">
            <div class="card-title">分享地址</div>
            <div class="muted-xs">将下方链接发送给同一局域网内的浏览器即可下载</div>
            <div class="link-row">
              <div class="link-box">${SHARE_URL}</div>
              <div class="link-icon-btn">${appIcon("qr-code", 15, "#0a0a0a")}</div>
              <div class="link-icon-btn">${appIcon("copy", 15, "#0a0a0a")}</div>
            </div>
          </div>
          <div class="card p14 access-card">
            <div class="card-title" style="padding-bottom:2px;">访问设置</div>
            ${renderSettingsRowBool("启用加密 (HTTPS)", true, false, true)}
            ${renderSettingsRowBool("分享链接自动接受", false, false, true)}
            ${renderSettingsRowBool("访问需要 PIN", true, false, true)}
            <div class="set-row last pc">
              <span class="muted-sm" style="flex:1;">当前 PIN：${SHARE_PIN}</span>
              <div class="btn outline xs">编辑</div>
            </div>
          </div>
        </div>
      </div>
      ${phoneHomeIndicatorOnly()}
    </div>`;
  }

  // 05 Settings (Phone: NO 保存目录 row, matching is_directory_picker_supported() == false)
  return `<div class="app-screen">
    ${phoneStatusBar()}
    ${renderTabHeader("设置", "", "", false)}
    <div class="app-canvas">
      <div class="phone-body compact-gap">
        ${renderSettingsSection(
          "外观",
          renderSettingsRowValue("主题", "浅色") +
            renderSettingsRowValue("配色", "NearSend", true),
        )}
        ${renderSettingsSection(
          "接收",
          renderSettingsRowBool("接收需要 PIN", false) +
            renderSettingsRowBool("自动接受(全部)", false) +
            renderSettingsRowBool("自动接受(仅收藏夹)", true) +
            renderSettingsRowBool("自动完成", true) +
            renderSettingsRowBool("保存到历史", true, true),
        )}
        ${renderSettingsSection(
          "网络",
          renderServerControlRow(false) +
            renderSettingsRowValue("别名", DEVICE_ALIAS) +
            renderSettingsRowValue("端口", DEVICE_PORT, true),
        )}
      </div>
    </div>
    ${phoneBottomNav("settings", false)}
  </div>`;
}

// ============================================================================
// Inner Screen Renderers: Tablet (1180x706) & PC (1280x662)
// ============================================================================

function renderWideScreen(num, isPc) {
  const tierClass = isPc ? "tier-pc" : "tier-pad";
  const topStatus = isPc ? pcSystemTitlebar() : padStatusBar();

  if (num === 1) {
    // 01 Receive Home (Sidebar + 2-column Receive canvas)
    const statusBadge = `<span class="status-pill"><span class="dot-primary"></span>正在接收</span>`;
    const actions = `<div class="circle-actions">
      <div class="toolbar-pill ${isPc ? "pc" : ""}">${appIcon("history", 15, "#0a0a0a")}<span>历史记录</span></div>
      <div class="circle-btn">${appIcon("info", 15, "#0a0a0a")}</div>
    </div>`;

    return `<div class="app-screen ${tierClass}">
      ${topStatus}
      <div class="wide-shell">
        ${renderSidebar("receive", isPc, 0)}
        <div class="wide-main">
          ${renderTabHeader("接收", statusBadge, actions, isPc)}
          <div class="app-canvas">
            <div class="wide-two-col receive-cols">
              <div class="col-flex">
                <div class="card hero-card wide">
                  <div class="hero-logo-wrap wide">${brandLogo(152, "#3f8336", 22)}</div>
                  <div class="hero-alias wide">${DEVICE_ALIAS}</div>
                  <div class="hero-badges">
                    <span class="id-pill-lg">${DEVICE_ID_TAG}</span>
                  </div>
                  <div class="hero-caption wide">同一局域网下的设备可发现并向本机发送文件或文本</div>
                </div>
              </div>
              <div class="col-fixed ${isPc ? "w380" : "w360"}">
                ${renderQuickSaveCard(isPc, true)}
                ${renderServiceInfoCard()}
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>`;
  }

  if (num === 2) {
    // 02 Send Tab (Sidebar with count badge + 2-column Send canvas WITH 文件夹 tile)
    const modeBadge = `<span class="pill-muted">单接收者</span>`;
    return `<div class="app-screen ${tierClass}">
      ${topStatus}
      <div class="wide-shell">
        ${renderSidebar("send", isPc, SELECTED_FILES.length)}
        <div class="wide-main">
          ${renderTabHeader("发送", modeBadge, renderSendActionButtons(), isPc)}
          <div class="app-canvas">
            <div class="wide-two-col send-cols">
              <div class="col-fixed ${isPc ? "w356" : "w336"}">
                <div class="card p16">
                  <div class="card-title">选择内容</div>
                  ${renderContentTiles(true, true)}
                </div>
                ${renderSelectedFilesCard(true)}
              </div>
              <div class="col-flex send-right">
                <div class="sec-head-row">
                  <div class="sec-heading">附近的设备</div>
                  <span class="pill-primary">${NEARBY_DEVICES.length} 台在线</span>
                </div>
                <div class="device-list">
                  ${NEARBY_DEVICES.map((d) => renderDeviceCard(d, isPc)).join("")}
                </div>
                <div class="send-footer-hints">
                  <div class="btn ghost sm">故障排查</div>
                  <div class="muted-xs">选择文件并点击附近设备即可发送</div>
                </div>
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>`;
  }

  if (num === 3) {
    // 03 Receive Incoming Transfer (full-window route, centered max_w 760px, bottom action bar)
    return `<div class="app-screen ${tierClass}">
      ${topStatus}
      ${renderPageHeader("接收传输", "", isPc)}
      <div class="app-canvas">
        <div class="transfer-wrap wide">
          <div class="transfer-hero-circle">${appIcon("loader", 28, "var(--primary)", "transform:rotate(42deg);")}</div>
          <div class="transfer-sender">MateBook Pro</div>
          <div class="transfer-tags">
            <span class="sender-tag">#42</span>
            <span class="sender-tag">OpenHarmony</span>
          </div>
          <div class="card p16 transfer-card">
            <div class="transfer-card-head">
              <div class="transfer-mini-icon">${appIcon("loader", 17, "var(--primary)", "transform:rotate(120deg);")}</div>
              <div class="transfer-head-text">
                <div class="transfer-status-title">正在接收</div>
                <div class="transfer-status-cap">14.2 MB / 18.6 MB · 76% · 46.8 MB/s</div>
              </div>
            </div>
            <div class="transfer-subtitle">发送给你 3 个文件</div>
            <div class="overall-prog">
              <div class="overall-prog-row">
                <span class="muted-xs">总进度</span>
                <span class="prog-pct">76%</span>
              </div>
              ${progressBar(76)}
            </div>
            <div class="file-progress-list">
              <div class="rx-file-row">
                <div class="rx-file-top">
                  <div class="rx-check">${appIcon("check", 12, "var(--primary)")}</div>
                  ${appIcon("file", 16, "var(--muted-fg)")}
                  <div class="rx-file-info">
                    <div class="rx-file-name">产品设计规范.pdf</div>
                    <div class="rx-file-meta muted">已保存</div>
                  </div>
                </div>
              </div>
              <div class="rx-file-row">
                <div class="rx-file-top">
                  <div class="rx-check">${appIcon("loader", 12, "var(--primary)", "transform:rotate(65deg);")}</div>
                  ${appIcon("file", 16, "var(--muted-fg)")}
                  <div class="rx-file-info">
                    <div class="rx-file-name">发布会演示.pptx</div>
                    <div class="rx-file-meta active">10.4 MB / 14.8 MB · 46.8 MB/s</div>
                  </div>
                </div>
                <div class="rx-file-bar">${progressBar(70)}</div>
              </div>
              <div class="rx-file-row">
                <div class="rx-file-top">
                  <div class="rx-check">${appIcon("check", 12, "var(--primary)")}</div>
                  ${appIcon("book-open", 16, "var(--muted-fg)")}
                  <div class="rx-file-info">
                    <div class="rx-file-name">会议纪要.txt</div>
                    <div class="rx-file-meta muted">620.0 KB</div>
                  </div>
                </div>
              </div>
            </div>
          </div>
        </div>
      </div>
      <div class="bottom-action-bar">
        <div class="bottom-bar-inner wide-center">
          <div class="btn outline full w320">取消接收</div>
        </div>
      </div>
    </div>`;
  }

  if (num === 4) {
    // 04 Web Link Share & QR Code (full-window 2-column route)
    const refreshBtn = `<div class="ghost-circle">${appIcon("refresh", 16, "#0a0a0a")}</div>`;
    return `<div class="app-screen ${tierClass}">
      ${topStatus}
      ${renderPageHeader("分享链接", refreshBtn, isPc)}
      <div class="app-canvas">
        <div class="wide-two-col web-cols">
          <div class="col-flex">
            <div class="card p18 qr-card">
              <div class="card-head">
                <span class="card-title">浏览器扫码下载</span>
                <span class="pill-primary">HTTPS</span>
              </div>
              <div class="qr-stage">
                <div class="qr-frame">${buildQrSvg(isPc ? 168 : 182)}</div>
              </div>
              <div class="qr-url">${SHARE_URL}</div>
              <div class="qr-pin-pill">访问 PIN：${SHARE_PIN}</div>
            </div>
            <div class="card p16">
              <div class="card-title">分享地址</div>
              <div class="muted-xs">将下方链接发送给同一局域网内的浏览器即可下载</div>
              <div class="link-row">
                <div class="link-box">${SHARE_URL}</div>
                <div class="link-icon-btn">${appIcon("qr-code", 15, "#0a0a0a")}</div>
                <div class="link-icon-btn">${appIcon("copy", 15, "#0a0a0a")}</div>
              </div>
            </div>
          </div>
          <div class="col-fixed w360">
            <div class="card p16 access-card">
              <div class="card-title" style="padding-bottom:6px;">访问设置</div>
              ${renderSettingsRowBool("启用加密 (HTTPS)", true, false, isPc)}
              ${renderSettingsRowBool("分享链接自动接受", false, false, isPc)}
              ${renderSettingsRowBool("访问需要 PIN", true, false, isPc)}
              <div class="set-row last ${isPc ? "pc" : ""}">
                <span class="muted-sm" style="flex:1;">当前 PIN：${SHARE_PIN}</span>
                <div class="btn outline xs">编辑</div>
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>`;
  }

  // 05 Settings (Sidebar + 2-column settings grid INCLUDING 保存目录 on Pad & PC)
  return `<div class="app-screen ${tierClass}">
    ${topStatus}
    <div class="wide-shell">
      ${renderSidebar("settings", isPc, 0)}
      <div class="wide-main">
        ${renderTabHeader("设置", "", "", isPc)}
        <div class="app-canvas">
          <div class="wide-two-col settings-cols">
            <div class="col-eq">
              ${renderSettingsSection(
                "外观",
                renderSettingsRowValue("主题", "浅色", false, isPc) +
                  renderSettingsRowValue("配色", "NearSend", true, isPc),
              )}
              ${renderSettingsSection(
                "接收",
                renderSettingsRowBool("接收需要 PIN", false, false, isPc) +
                  renderSettingsRowBool("自动接受(全部)", false, false, isPc) +
                  renderSettingsRowBool("自动接受(仅收藏夹)", true, false, isPc) +
                  renderSettingsRowBool("自动完成", true, false, isPc) +
                  renderSettingsRowBool("保存到历史", true, false, isPc) +
                  renderSettingsRowValue("保存目录", SAVE_DIR, true, isPc),
              )}
            </div>
            <div class="col-eq">
              ${renderSettingsSection(
                "网络",
                renderServerControlRow(isPc) +
                  renderSettingsRowValue("别名", DEVICE_ALIAS, false, isPc) +
                  renderSettingsRowValue("端口", DEVICE_PORT, true, isPc),
              )}
              ${renderSettingsSection(
                "其他",
                renderSettingsRowNav("关于", false, isPc) +
                  renderSettingsRowNav("支持", false, isPc) +
                  renderSettingsRowNav("开源协议", false, isPc) +
                  renderSettingsRowNav("更新日志", false, isPc) +
                  renderSettingsRowBool("高级设置", false, true, isPc),
              )}
            </div>
          </div>
        </div>
      </div>
    </div>
  </div>`;
}

// ============================================================================
// Poster Definitions (5 slides x 3 form factors = 15 AppGallery posters)
// ============================================================================

const SLIDES = [
  {
    num: 1,
    slug: "01-receive",
    bg: "linear-gradient(160deg, #f7faf6 0%, #f1f6f1 48%, #f6f8f5 100%)",
    orb1: "rgba(76, 159, 65, 0.14)",
    orb2: "rgba(130, 198, 120, 0.12)",
    tag: {
      phone: "HarmonyOS 手机版",
      pad: "HarmonyOS 平板版",
      pc: "HarmonyOS 电脑版",
    },
    headline: "局域网极速快传",
    sub: {
      phone: "免登录免流量，打开即被同网段设备发现，隐私留在本机",
      pad: "大屏双栏布局，本机识别码、自动保存与服务信息一目了然",
      pc: "桌面端即开即收，跨设备文件与文本在局域网内安全直达",
    },
    chips: ["LocalSend 协议", "自动保存策略", "HTTPS 加密"],
  },
  {
    num: 2,
    slug: "02-send",
    bg: "linear-gradient(160deg, #f6f9f8 0%, #f0f5f4 50%, #f7f9f6 100%)",
    orb1: "rgba(76, 159, 65, 0.13)",
    orb2: "rgba(56, 168, 134, 0.11)",
    tag: {
      phone: "附近设备发现",
      pad: "双栏内容发送",
      pc: "高效跨端互传",
    },
    headline: "多端发现，一键直发",
    sub: {
      phone: "自动发现局域网内鸿蒙与多平台设备，轻点即可发送文件与文本",
      pad: "左选内容右选设备，支持文件、文件夹、文本与剪贴板一键直传",
      pc: "文件与整个文件夹轻松挑选，收藏可信设备让日常互传更高效",
    },
    chips: ["自动设备发现", "常用设备收藏", "文件与剪贴板"],
  },
  {
    num: 3,
    slug: "03-transfer",
    bg: "linear-gradient(160deg, #f7faf7 0%, #f2f7f3 50%, #f6f8fa 100%)",
    orb1: "rgba(76, 159, 65, 0.14)",
    orb2: "rgba(34, 197, 94, 0.10)",
    tag: {
      phone: "高速直连传输",
      pad: "实时进度追踪",
      pc: "多文件稳定直传",
    },
    headline: "高速直传，进度清晰",
    sub: {
      phone: "局域网点对点无损传输，实时展示总体进度与单文件速率",
      pad: "每份文件的接收速率与保存状态一目了然，随时掌控传输节奏",
      pc: "多文件并行稳定直传，原画无损直达本机，全程可控可取消",
    },
    chips: ["局域网满速", "逐项进度跟踪", "原画无损直达"],
  },
  {
    num: 4,
    slug: "04-web-share",
    bg: "linear-gradient(160deg, #f7f9fb 0%, #f1f6f3 50%, #f8faf7 100%)",
    orb1: "rgba(76, 159, 65, 0.12)",
    orb2: "rgba(59, 130, 246, 0.09)",
    tag: {
      phone: "链接与扫码分享",
      pad: "浏览器扫码下载",
      pc: "免装客户端互传",
    },
    headline: "扫码分享，浏览器直下",
    sub: {
      phone: "对方无需安装客户端，扫码打开局域网链接即可安全下载",
      pad: "内置二维码与分享地址卡片，支持 HTTPS 加密与访问 PIN 保护",
      pc: "跨系统临时分享无需配对，任意设备浏览器扫码即刻获取文件",
    },
    chips: ["免装客户端", "二维码直连", "PIN 访问保护"],
  },
  {
    num: 5,
    slug: "05-settings",
    bg: "linear-gradient(160deg, #f8faf7 0%, #f3f5f6 50%, #f6f9f5 100%)",
    orb1: "rgba(76, 159, 65, 0.12)",
    orb2: "rgba(100, 116, 139, 0.09)",
    tag: {
      phone: "个性主题与安全",
      pad: "多端精细设置",
      pc: "桌面级配置中心",
    },
    headline: "多维定制，安全可控",
    sub: {
      phone: "自定义主题配色与接收 PIN 校验，按需启停本地传输服务",
      pad: "双栏分组设置清晰有序，外观主题、保存目录与服务控制尽在掌握",
      pc: "自由设定设备别名、端口、保存目录与配色方案，贴合个人习惯",
    },
    chips: ["多款主题配色", "PIN 安全校验", "本地服务可控"],
  },
];

// ============================================================================
// Stylesheet (exact NearSend GPUI Light Theme tokens + AppGallery framing)
// ============================================================================

const BASE_CSS = `
:root {
  --bg: #ffffff;
  --canvas: #f9f9f9;
  --fg: #0a0a0a;
  --muted: #f5f5f5;
  --muted-fg: #737373;
  --secondary: #e5e5e5;
  --border: rgba(229, 229, 229, 0.82);
  --line: rgba(229, 229, 229, 0.75);
  --sidebar: #fafafa;
  --sidebar-border: rgba(229, 229, 229, 0.85);
  --primary: #3f8336;
  --primary-fg: #ffffff;
  --primary-tint: rgba(63, 131, 54, 0.13);
  --primary-tint-soft: rgba(63, 131, 54, 0.08);
  --primary-border: rgba(63, 131, 54, 0.28);
  --success: #22c55e;
  --danger: #ef4444;
  --switch-off: #d4d4d4;
  --radius-card: 16px;
  --sans: "HarmonyOS Sans SC", "PingFang SC", -apple-system, BlinkMacSystemFont, "Helvetica Neue", "Noto Sans CJK SC", sans-serif;
  --mono: "JetBrains Mono", "SF Mono", ui-monospace, Menlo, monospace;
}

* { box-sizing: border-box; margin: 0; padding: 0; }
html, body {
  width: 100%; height: 100%; overflow: hidden;
  font-family: var(--sans);
  -webkit-font-smoothing: antialiased;
  text-rendering: optimizeLegibility;
}

/* ==================== Poster Shell ==================== */
.poster {
  width: 100%; height: 100%;
  position: relative; overflow: hidden;
  display: flex; flex-direction: column; align-items: center;
}
.poster-grid {
  position: absolute; inset: 0;
  background-image: radial-gradient(rgba(10, 16, 10, 0.055) 1px, transparent 1px);
  background-size: 28px 28px;
  mask-image: linear-gradient(180deg, rgba(0,0,0,.7) 0%, rgba(0,0,0,.22) 55%, transparent 100%);
  pointer-events: none;
}
.poster-orb {
  position: absolute; border-radius: 50%; filter: blur(95px); pointer-events: none;
}
.poster-watermark {
  position: absolute; opacity: 0.055; pointer-events: none;
}
.editorial {
  position: relative; z-index: 2;
  display: flex; flex-direction: column; align-items: center; text-align: center;
}
.eyebrow-pill {
  display: inline-flex; align-items: center; gap: 10px;
  padding: 7px 18px 7px 9px; border-radius: 999px;
  background: rgba(255, 255, 255, 0.86);
  border: 1px solid rgba(10, 16, 10, 0.08);
  box-shadow: 0 2px 10px rgba(10, 16, 10, 0.045);
  font-weight: 600; color: #161b16; letter-spacing: -0.01em;
}
.eyebrow-dot { width: 4px; height: 4px; border-radius: 50%; background: #c2cbc2; }
.eyebrow-tag { color: #3d8533; font-weight: 600; }
.headline {
  font-weight: 700; color: #0f1410;
  letter-spacing: -0.03em; line-height: 1.12;
}
.subtitle {
  color: #546057; font-weight: 450; line-height: 1.44;
}
.chips {
  display: flex; align-items: center; justify-content: center; gap: 10px; flex-wrap: wrap;
}
.chip {
  font-weight: 500; color: #364238;
  background: rgba(255, 255, 255, 0.82);
  border: 1px solid rgba(10, 16, 10, 0.08);
  border-radius: 999px;
  box-shadow: 0 1px 4px rgba(10, 16, 10, 0.035);
}

/* ==================== Hardware Frames ==================== */
.stage { position: relative; z-index: 2; display: flex; align-items: center; justify-content: center; }

.phone-chassis {
  width: 726px; height: 1428px; border-radius: 64px; padding: 15px;
  background: linear-gradient(145deg, #e5e8ed 0%, #c8cdd5 32%, #afb5bf 68%, #dde0e7 100%);
  box-shadow:
    0 46px 100px -24px rgba(10, 16, 12, 0.23),
    0 18px 36px -14px rgba(10, 16, 12, 0.13),
    inset 0 1px 1px rgba(255, 255, 255, 0.95),
    inset 0 -2px 4px rgba(10, 16, 12, 0.14);
}
.phone-bezel {
  width: 100%; height: 100%; border-radius: 50px; padding: 8px;
  background: #14171d;
  box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.08);
  overflow: hidden;
}
.phone-viewport {
  width: 100%; height: 100%; border-radius: 42px; overflow: hidden;
  background: var(--bg); position: relative;
}
.phone-scale {
  width: 390px; height: 790px;
  transform: scale(1.7435897);
  transform-origin: top left;
}

.pad-chassis {
  width: 1544px; height: 946px; border-radius: 38px; padding: 15px;
  background: linear-gradient(145deg, #e7eaef 0%, #cdd2da 35%, #b9bfc9 70%, #e0e4eb 100%);
  box-shadow:
    0 42px 92px -22px rgba(10, 16, 12, 0.22),
    0 16px 32px -12px rgba(10, 16, 12, 0.12),
    inset 0 1px 1px rgba(255, 255, 255, 0.95);
  position: relative;
}
.pad-bezel {
  width: 100%; height: 100%; border-radius: 26px; padding: 11px;
  background: #14171d; position: relative; overflow: hidden;
}
.pad-cam {
  position: absolute; top: 4px; left: 50%; transform: translateX(-50%);
  width: 7px; height: 7px; border-radius: 50%; background: #2a303c;
  box-shadow: inset 0 0 2px #000;
}
.pad-viewport {
  width: 100%; height: 100%; border-radius: 17px; overflow: hidden;
  background: var(--bg); position: relative;
}
.pad-scale {
  width: 1180px; height: 706px;
  transform: scale(1.2644068);
  transform-origin: top left;
}

.pc-stage-wrap {
  display: flex; flex-direction: column; align-items: center; gap: 14px;
}
.pc-window {
  width: 1520px; height: 786px; border-radius: 18px; overflow: hidden;
  background: var(--bg);
  border: 1px solid rgba(10, 16, 12, 0.13);
  box-shadow:
    0 44px 96px -22px rgba(10, 16, 12, 0.21),
    0 14px 30px -10px rgba(10, 16, 12, 0.11),
    0 0 0 1px rgba(255, 255, 255, 0.65) inset;
  position: relative;
}
.pc-scale {
  width: 1280px; height: 662px;
  transform: scale(1.1875);
  transform-origin: top left;
}
.pc-dock {
  display: flex; align-items: center; gap: 12px;
  padding: 8px 18px; border-radius: 18px;
  background: rgba(255, 255, 255, 0.76);
  border: 1px solid rgba(10, 16, 12, 0.08);
  box-shadow: 0 8px 24px rgba(10, 16, 12, 0.08), inset 0 1px 0 #fff;
  backdrop-filter: blur(16px);
}
.dock-dot {
  width: 30px; height: 30px; border-radius: 9px;
  background: linear-gradient(180deg, #f4f6f8 0%, #e7eaef 100%);
  border: 1px solid rgba(10, 16, 12, 0.08);
  display: flex; align-items: center; justify-content: center;
}
.dock-active { position: relative; }
.dock-active::after {
  content: ""; position: absolute; bottom: -5px; left: 50%; transform: translateX(-50%);
  width: 10px; height: 3px; border-radius: 2px; background: var(--primary);
}

/* ==================== App Screen & Chrome ==================== */
.app-screen {
  width: 100%; height: 100%;
  background: var(--bg); color: var(--fg);
  display: flex; flex-direction: column;
  position: relative; overflow: hidden;
}
.app-screen.tier-pc { --radius-card: 12px; }

.phone-status {
  height: 40px; padding: 0 22px; flex-shrink: 0;
  display: flex; align-items: center; justify-content: space-between;
  background: var(--bg);
}
.st-time { font-size: 14px; font-weight: 600; font-variant-numeric: tabular-nums; }
.st-pill { width: 76px; height: 20px; border-radius: 999px; background: #101319; }
.st-right { display: flex; align-items: center; gap: 7px; }
.st-bat {
  width: 22px; height: 11px; border-radius: 3px;
  border: 1.4px solid #0a0a0a; padding: 1.5px; position: relative;
}
.st-bat::after {
  content: ""; position: absolute; right: -3px; top: 2.5px;
  width: 2px; height: 4px; border-radius: 0 1px 1px 0; background: #0a0a0a;
}
.st-bat-fill { width: 100%; height: 100%; border-radius: 1px; background: #0a0a0a; }

.pad-status {
  height: 26px; padding: 0 20px; flex-shrink: 0;
  display: flex; align-items: center; justify-content: space-between;
  font-size: 12px; font-weight: 600; background: var(--bg);
  font-variant-numeric: tabular-nums;
}

/* Headers matching chrome.rs tab_header & page_header */
.tab-header, .page-header {
  height: 52px; padding: 0 16px; flex-shrink: 0;
  display: flex; align-items: center; justify-content: space-between; gap: 12px;
  background: var(--bg); border-bottom: 1px solid var(--line);
}
.tier-pad .tab-header, .tier-pc .tab-header { padding: 0 24px; }
.tab-header.pc, .page-header.pc { height: 48px; }
.tab-header-left { display: flex; align-items: center; gap: 10px; min-width: 0; flex: 1; }
.tab-title { font-size: 18px; font-weight: 600; color: var(--fg); }
.tab-header.pc .tab-title { font-size: 16px; }
.tab-header-right { display: flex; align-items: center; gap: 8px; flex-shrink: 0; }

.page-header { justify-content: flex-start; gap: 6px; }
.page-header-title { flex: 1; font-size: 18px; font-weight: 600; color: var(--fg); }
.page-header.pc .page-header-title { font-size: 16px; }
.ghost-circle {
  width: 40px; height: 40px; border-radius: 999px;
  display: flex; align-items: center; justify-content: center; flex-shrink: 0;
}

.pc-sys-titlebar {
  height: 34px; padding: 0 12px; flex-shrink: 0;
  display: flex; align-items: center; justify-content: space-between;
  background: #f0f2f4; border-bottom: 1px solid rgba(10, 16, 12, 0.06);
}
.pc-sys-icon {
  width: 22px; height: 22px; border-radius: 6px;
  display: flex; align-items: center; justify-content: center;
}
.pc-sys-controls { display: flex; align-items: center; gap: 14px; padding-right: 4px; }
.pc-sys-btn {
  width: 22px; height: 22px; border-radius: 5px;
  display: flex; align-items: center; justify-content: center;
}

.circle-actions { display: flex; align-items: center; gap: 6px; flex-shrink: 0; }
.circle-btn {
  width: 40px; height: 40px; border-radius: 999px;
  background: var(--muted);
  display: flex; align-items: center; justify-content: center; flex-shrink: 0;
}
.tier-pc .circle-btn { width: 34px; height: 34px; }
.toolbar-pill {
  height: 36px; padding: 0 12px; border-radius: 999px;
  background: var(--bg); border: 1px solid var(--border);
  display: inline-flex; align-items: center; gap: 6px;
  font-size: 13px; font-weight: 500; color: var(--fg);
}
.toolbar-pill.pc { height: 32px; font-size: 12.5px; }

.status-pill {
  display: inline-flex; align-items: center; gap: 6px;
  padding: 3px 9px; border-radius: 999px;
  background: rgba(76, 159, 65, 0.12);
  color: var(--primary); font-size: 12px; font-weight: 500;
}
.dot-primary {
  width: 7px; height: 7px; border-radius: 50%; background: var(--primary);
  display: inline-block; flex-shrink: 0;
}
.pill-muted {
  display: inline-flex; align-items: center;
  padding: 3px 9px; border-radius: 999px;
  background: var(--muted); color: var(--muted-fg);
  font-size: 12px; font-weight: 500;
}
.pill-primary {
  display: inline-flex; align-items: center;
  padding: 2px 8px; border-radius: 999px;
  background: rgba(76, 159, 65, 0.14); color: var(--primary);
  font-size: 12px; font-weight: 500;
}

/* ==================== Sidebar & Bottom Nav ==================== */
.wide-shell { flex: 1; display: flex; min-height: 0; overflow: hidden; }
.sidebar {
  width: 236px; background: var(--sidebar); border-right: 1px solid var(--sidebar-border);
  display: flex; flex-direction: column; flex-shrink: 0;
}
.sidebar.pc { width: 220px; }
.sb-top {
  height: 52px; padding: 0 14px; flex-shrink: 0;
  display: flex; align-items: center; gap: 10px;
  border-bottom: 1px solid rgba(229, 229, 229, 0.65);
}
.sidebar.pc .sb-top { height: 48px; }
.sb-brand { flex: 1; font-size: 16px; font-weight: 600; color: var(--fg); letter-spacing: -0.015em; }
.sb-toggle {
  width: 28px; height: 28px; border-radius: 7px;
  display: flex; align-items: center; justify-content: center; flex-shrink: 0;
}
.sb-nav {
  flex: 1; padding: 10px; display: flex; flex-direction: column; gap: 4px;
}
.sb-item {
  height: 42px; padding: 0 11px; border-radius: 10px;
  border: 1px solid transparent;
  display: flex; align-items: center; gap: 10px;
  font-size: 14px; font-weight: 500; color: var(--muted-fg);
}
.sidebar.pc .sb-item { height: 36px; border-radius: 8px; }
.sb-item.active {
  background: var(--bg); border-color: rgba(229, 229, 229, 0.9);
  color: var(--fg); font-weight: 600;
  box-shadow: 0 1px 2px rgba(0, 0, 0, 0.05);
}
.sb-label { flex: 1; }
.sb-count {
  padding: 1px 6px; border-radius: 999px;
  background: rgba(76, 159, 65, 0.14); color: var(--primary);
  font-size: 12px; font-weight: 600; font-variant-numeric: tabular-nums;
}
.sb-foot {
  padding: 11px 14px; border-top: 1px solid rgba(229, 229, 229, 0.75);
  display: flex; align-items: center; justify-content: space-between; gap: 8px;
}
.sb-status {
  display: flex; align-items: center; gap: 7px;
  font-size: 12px; font-weight: 500; color: var(--muted-fg);
}
.sb-id-pill {
  padding: 2px 7px; border-radius: 999px;
  background: rgba(76, 159, 65, 0.12); color: var(--primary);
  font-size: 12px; font-weight: 500; font-variant-numeric: tabular-nums;
}
.wide-main { flex: 1; min-width: 0; display: flex; flex-direction: column; }

.phone-bottom {
  background: var(--bg); border-top: 1px solid var(--line);
  display: flex; flex-direction: column; align-items: center; flex-shrink: 0;
}
.phone-tabs { width: 100%; height: 60px; display: flex; align-items: center; }
.phone-tab {
  flex: 1; display: flex; flex-direction: column; align-items: center; justify-content: center;
  gap: 3px; font-size: 12px; font-weight: 500; color: var(--muted-fg);
}
.phone-tab.active { color: var(--primary); font-weight: 600; }
.phone-tab-pill {
  position: relative; width: 52px; height: 28px; border-radius: 999px;
  display: flex; align-items: center; justify-content: center;
}
.phone-tab-pill.active { background: rgba(76, 159, 65, 0.14); }
.tab-dot {
  position: absolute; top: 3px; right: 10px;
  width: 7px; height: 7px; border-radius: 50%; background: var(--primary);
}
.phone-home-bar {
  width: 126px; height: 4.5px; border-radius: 99px;
  background: rgba(10, 10, 10, 0.2); margin: 2px 0 8px;
}
.phone-home-only {
  display: flex; justify-content: center; padding-top: 4px;
  background: var(--bg); flex-shrink: 0;
}

/* ==================== Canvas & Cards ==================== */
.app-canvas {
  flex: 1; min-height: 0; overflow: hidden;
  background: var(--canvas); display: flex; flex-direction: column;
}
.phone-body {
  padding: 16px; display: flex; flex-direction: column; gap: 16px;
}
.phone-body.compact-gap { gap: 11px; padding: 12px 16px; }
.phone-body.web-phone { gap: 11px; padding: 12px 16px; }

.wide-two-col {
  width: 100%; max-width: 1040px; margin: 0 auto;
  padding: 24px; display: flex; align-items: flex-start; gap: 20px;
}
.wide-two-col.receive-cols { align-items: stretch; }
.wide-two-col.receive-cols .col-flex { display: flex; flex-direction: column; }
.wide-two-col.send-cols { max-width: 1080px; }
.wide-two-col.web-cols { max-width: 1020px; }
.wide-two-col.settings-cols { max-width: 1080px; padding: 20px 24px; }
.col-flex { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 14px; }
.col-eq { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 16px; }
.col-fixed { flex-shrink: 0; display: flex; flex-direction: column; gap: 16px; }
.col-fixed.w360 { width: 360px; }
.col-fixed.w380 { width: 380px; }
.col-fixed.w336 { width: 336px; }
.col-fixed.w356 { width: 356px; }

.card {
  background: var(--bg); border: 1px solid var(--border);
  border-radius: var(--radius-card);
  display: flex; flex-direction: column; gap: 10px;
}
.card.p14 { padding: 14px; }
.card.p16 { padding: 16px; }
.card.p18 { padding: 18px; gap: 12px; }
.card-head { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
.card-title { font-size: 14px; font-weight: 600; color: var(--fg); }
.card-caption { font-size: 12px; line-height: 18px; color: var(--muted-fg); }
.muted-xs { font-size: 12px; color: var(--muted-fg); }
.muted-sm { font-size: 13.5px; color: var(--muted-fg); }

/* ==================== Slide 1: Receive ==================== */
.hero-card {
  padding: 24px; align-items: center; text-align: center; gap: 12px;
}
.hero-card.wide { flex: 1; padding: 30px; justify-content: center; gap: 14px; }
.hero-logo-wrap { width: 144px; height: 144px; display: flex; align-items: center; justify-content: center; }
.hero-logo-wrap.wide { width: 156px; height: 156px; }
.hero-alias { font-size: 24px; font-weight: 700; color: var(--fg); letter-spacing: -0.02em; }
.hero-alias.wide { font-size: 30px; }
.hero-badges { display: flex; align-items: center; justify-content: center; gap: 8px; flex-wrap: wrap; }
.id-pill-lg {
  padding: 4px 12px; border-radius: 999px;
  background: rgba(76, 159, 65, 0.14); color: var(--primary);
  font-size: 14px; font-weight: 600; font-variant-numeric: tabular-nums;
}
.endpoint-pill {
  padding: 4px 10px; border-radius: 999px;
  background: var(--muted); color: var(--muted-fg);
  font-size: 12px; font-weight: 500; font-variant-numeric: tabular-nums;
}
.hero-caption {
  max-width: 310px; font-size: 12px; line-height: 18px; color: var(--muted-fg);
}
.hero-caption.wide { max-width: 360px; }

.qs-track {
  width: 100%; height: 42px; padding: 3px; border-radius: 999px;
  background: var(--muted); border: 1px solid rgba(229, 229, 229, 0.65);
  display: flex; align-items: center;
}
.qs-track.pc { height: 36px; }
.qs-seg {
  flex: 1; height: 100%; border-radius: 999px;
  display: flex; align-items: center; justify-content: center;
  font-size: 13.5px; font-weight: 500; color: var(--muted-fg);
}
.qs-seg.active {
  background: var(--bg); color: var(--fg); font-weight: 600;
  box-shadow: 0 1px 2px rgba(0, 0, 0, 0.08);
}

.kv-list { display: flex; flex-direction: column; }
.kv-row {
  display: flex; align-items: center; justify-content: space-between; gap: 12px;
  padding: 8px 0; border-bottom: 1px solid rgba(229, 229, 229, 0.65);
  font-size: 12px;
}
.kv-row.last { border-bottom: none; padding-bottom: 2px; }
.kv-k { color: var(--muted-fg); flex-shrink: 0; }
.kv-v {
  color: var(--fg); font-weight: 500; text-align: right;
  font-variant-numeric: tabular-nums;
  white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
}

/* ==================== Slide 2: Send ==================== */
.sec-block { display: flex; flex-direction: column; gap: 10px; }
.sec-heading { font-size: 15px; font-weight: 600; color: var(--fg); }
.sec-head-row { display: flex; align-items: center; justify-content: space-between; gap: 10px; }

.tile-row-h { display: flex; gap: 10px; width: 100%; }
.tile-grid-2x2 { display: flex; flex-direction: column; gap: 8px; }
.tile-row { display: flex; gap: 8px; }
.content-tile {
  flex: 1; height: 74px; border-radius: 16px;
  background: var(--bg); border: 1px solid var(--border);
  display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 6px;
}
.content-tile.compact {
  height: 72px; border-radius: 12px;
  background: rgba(245, 245, 245, 0.62);
}
.tile-icon-box {
  width: 32px; height: 32px; border-radius: 8px;
  background: rgba(76, 159, 65, 0.12);
  display: flex; align-items: center; justify-content: center;
}
.tile-label { font-size: 12px; font-weight: 500; color: var(--fg); }

.sel-head { display: flex; align-items: center; gap: 8px; }
.sel-meta { flex: 1; display: flex; flex-direction: column; gap: 2px; }
.clear-x {
  width: 30px; height: 30px; border-radius: 999px;
  display: flex; align-items: center; justify-content: center;
}
.sel-file-chips {
  display: flex; gap: 7px; overflow: hidden;
  -webkit-mask-image: linear-gradient(90deg, #000 0%, #000 88%, transparent 100%);
  mask-image: linear-gradient(90deg, #000 0%, #000 88%, transparent 100%);
}
.sel-file-chip {
  height: 34px; max-width: 156px; padding: 0 9px; border-radius: 8px;
  background: rgba(245, 245, 245, 0.78); border: 1px solid rgba(229, 229, 229, 0.6);
  display: inline-flex; align-items: center; gap: 5px; flex-shrink: 0;
  font-size: 12px; font-weight: 500; color: var(--fg);
}
.sel-file-chip span { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.sel-file-rows { display: flex; flex-direction: column; gap: 6px; }
.sel-file-row {
  padding: 7px 10px; border-radius: 8px; background: rgba(245, 245, 245, 0.65);
  display: flex; align-items: center; gap: 8px; font-size: 12px;
}
.sel-file-name {
  flex: 1; min-width: 0; font-weight: 500; color: var(--fg);
  white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
}
.sel-file-size { color: var(--muted-fg); flex-shrink: 0; font-variant-numeric: tabular-nums; }
.sel-footer { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
.sel-footer-right { display: flex; align-items: center; gap: 8px; }

/* Buttons matching gpui-component 0.10.0 + NearSend primary_foreground=#000000 */
.btn {
  display: inline-flex; align-items: center; justify-content: center; gap: 5px;
  height: 36px; padding: 0 14px; border-radius: 8px;
  font-size: 13.5px; font-weight: 500; border: 1px solid transparent; white-space: nowrap;
}
.btn.sm { height: 32px; padding: 0 12px; font-size: 13px; }
.btn.xs { height: 30px; padding: 0 11px; font-size: 12.5px; }
.btn.full { width: 100%; height: 44px; font-size: 14.5px; font-weight: 500; }
.btn.w320 { max-width: 320px; }
.btn.primary {
  background: var(--primary); color: var(--primary-fg); font-weight: 600;
}
.btn.outline {
  background: var(--bg); color: var(--fg); border-color: #d4d4d4;
  box-shadow: 0 1px 2px rgba(0, 0, 0, 0.04);
}
.btn.ghost { background: transparent; color: var(--fg); }

.device-list { display: flex; flex-direction: column; gap: 8px; }
.tier-pad .device-list, .tier-pc .device-list { gap: 10px; }
.device-card {
  width: 100%; padding: 12px 14px; border-radius: var(--radius-card);
  background: var(--bg); border: 1px solid var(--border);
  display: flex; align-items: center; gap: 12px;
}
.tier-pad .device-card { padding: 14px 16px; }
.device-card.pc { padding: 12px 14px; }
.device-icon-box {
  width: 42px; height: 42px; border-radius: 12px; background: var(--muted);
  display: flex; align-items: center; justify-content: center; flex-shrink: 0;
}
.device-card.pc .device-icon-box { width: 38px; height: 38px; border-radius: 8px; }
.device-info { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 5px; }
.device-name { font-size: 15px; font-weight: 600; color: var(--fg); }
.device-badges { display: flex; align-items: center; gap: 6px; flex-wrap: wrap; }
.dev-badge {
  height: 22px; padding: 0 8px; border-radius: 999px;
  display: inline-flex; align-items: center;
  font-size: 11.5px; font-weight: 500;
  background: var(--bg); color: #525252; border: 1px solid #e5e5e5;
  font-variant-numeric: tabular-nums;
}
.dev-badge.proto {
  background: rgba(76, 159, 65, 0.14); color: var(--primary);
  border-color: rgba(76, 159, 65, 0.28);
}
.device-fav {
  width: 36px; height: 36px; border-radius: 999px;
  display: flex; align-items: center; justify-content: center; flex-shrink: 0;
}
.send-right { gap: 12px; }
.send-footer-hints {
  display: flex; flex-direction: column; align-items: center; gap: 4px; padding-top: 4px;
}

/* ==================== Slide 3: Receive Incoming Transfer ==================== */
.transfer-wrap {
  width: 100%; max-width: 760px; margin: 0 auto;
  padding: 20px 16px; display: flex; flex-direction: column; align-items: center; gap: 12px;
}
.transfer-wrap.wide { padding: 24px; gap: 14px; }
.tier-pc .transfer-wrap.wide { padding: 14px 24px; gap: 9px; }
.tier-pc .transfer-hero-circle { width: 54px; height: 54px; }
.tier-pc .transfer-sender { font-size: 21px; }
.tier-pc .transfer-card { margin-top: 2px; padding: 14px 16px; gap: 10px; }
.tier-pc .rx-file-row { padding: 8px 10px; gap: 6px; }
.tier-pc .bottom-bar-inner.wide-center { padding: 10px 24px; }
.tier-pc .btn.full { height: 40px; }
.transfer-hero-circle {
  width: 64px; height: 64px; border-radius: 999px;
  background: rgba(76, 159, 65, 0.14); border: 1px solid rgba(76, 159, 65, 0.3);
  display: flex; align-items: center; justify-content: center;
}
.transfer-sender { font-size: 24px; font-weight: 600; color: var(--fg); letter-spacing: -0.02em; }
.transfer-tags { display: flex; align-items: center; gap: 8px; }
.sender-tag {
  padding: 3px 10px; border-radius: 999px;
  background: rgba(10, 10, 10, 0.08);
  font-size: 13.5px; font-weight: 600; color: var(--fg);
}
.transfer-card { width: 100%; margin-top: 4px; gap: 14px; }
.transfer-card-head { display: flex; align-items: flex-start; gap: 12px; }
.transfer-mini-icon {
  width: 42px; height: 42px; border-radius: 10px;
  background: rgba(76, 159, 65, 0.12);
  display: flex; align-items: center; justify-content: center; flex-shrink: 0;
}
.transfer-head-text { flex: 1; display: flex; flex-direction: column; gap: 3px; }
.transfer-status-title { font-size: 20px; font-weight: 600; color: var(--fg); }
.transfer-status-cap {
  font-size: 13.5px; color: var(--muted-fg); font-variant-numeric: tabular-nums;
}
.transfer-subtitle { font-size: 15px; color: var(--fg); }
.overall-prog { display: flex; flex-direction: column; gap: 7px; }
.overall-prog-row { display: flex; align-items: center; justify-content: space-between; }
.prog-pct { font-size: 12px; font-weight: 600; color: var(--primary); font-variant-numeric: tabular-nums; }

.ns-progress {
  width: 100%; height: 8px; border-radius: 4px;
  background: rgba(76, 159, 65, 0.18); overflow: hidden;
}
.ns-progress-fill { height: 100%; border-radius: 4px; }

.file-progress-list { display: flex; flex-direction: column; gap: 8px; }
.rx-file-row {
  padding: 10px; border-radius: 10px;
  background: var(--primary-tint-soft); border: 1px solid rgba(76, 159, 65, 0.26);
  display: flex; flex-direction: column; gap: 8px;
}
.rx-file-top { display: flex; align-items: center; gap: 10px; }
.rx-check {
  width: 24px; height: 24px; border-radius: 999px;
  background: rgba(76, 159, 65, 0.16); border: 1px solid rgba(76, 159, 65, 0.45);
  display: flex; align-items: center; justify-content: center; flex-shrink: 0;
}
.rx-file-info { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 2px; }
.rx-file-name { font-size: 15px; font-weight: 600; color: var(--fg); }
.rx-file-meta { font-size: 12px; font-variant-numeric: tabular-nums; }
.rx-file-meta.active { color: var(--primary); }
.rx-file-meta.muted { color: var(--muted-fg); }

.bottom-action-bar {
  width: 100%; flex-shrink: 0;
  background: var(--bg); border-top: 1px solid var(--line);
}
.bottom-bar-inner {
  width: 100%; max-width: 760px; margin: 0 auto; padding: 12px 16px;
}
.bottom-bar-inner.wide-center {
  display: flex; justify-content: center; padding: 12px 24px;
}

/* ==================== Slide 4: Web Send ==================== */
.qr-card { align-items: center; }
.qr-card .card-head { width: 100%; }
.qr-stage {
  padding: 10px; border-radius: 14px; background: rgba(245, 245, 245, 0.6);
}
.qr-frame {
  padding: 8px; border-radius: 10px; background: #ffffff;
  border: 1px solid var(--border);
}
.qr-url {
  max-width: 340px; font-size: 12px; color: var(--muted-fg); text-align: center;
  white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
  font-variant-numeric: tabular-nums;
}
.qr-pin-pill {
  padding: 3px 10px; border-radius: 999px;
  background: rgba(76, 159, 65, 0.12); color: var(--primary);
  font-size: 12px; font-weight: 600; font-variant-numeric: tabular-nums;
}
.link-row { display: flex; align-items: center; gap: 6px; width: 100%; }
.link-box {
  flex: 1; min-width: 0; padding: 8px 10px; border-radius: 8px;
  background: var(--muted); color: var(--fg); font-size: 12px;
  white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
  font-variant-numeric: tabular-nums;
}
.link-icon-btn {
  width: 32px; height: 32px; border-radius: 8px;
  display: flex; align-items: center; justify-content: center; flex-shrink: 0;
}
.access-card { gap: 0; }

/* ==================== Slide 5: Settings & Switches ==================== */
.set-sec { display: flex; flex-direction: column; gap: 7px; }
.set-sec-title { padding: 0 4px; font-size: 13.5px; font-weight: 600; color: var(--muted-fg); }
.set-card { padding: 4px 14px; gap: 0; }
.set-row {
  min-height: 46px; display: flex; align-items: center; gap: 10px;
  border-bottom: 1px solid rgba(229, 229, 229, 0.65);
}
.set-row.pc { min-height: 42px; }
.set-row.last { border-bottom: none; }
.set-label { flex: 1; min-width: 0; font-size: 14px; color: var(--fg); }
.set-val {
  font-size: 13.5px; color: var(--muted-fg); max-width: 220px;
  white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
  font-variant-numeric: tabular-nums;
}
.server-acts { display: flex; align-items: center; gap: 2px; }
.server-act-btn {
  width: 34px; height: 34px; border-radius: 999px;
  display: flex; align-items: center; justify-content: center;
}

/* gpui-component Switch::large() -> 44x24px, thumb 20x20px, inset 2px */
.ns-switch {
  width: 44px; height: 24px; padding: 2px; border-radius: 999px;
  background: var(--switch-off);
  display: flex; align-items: center; justify-content: flex-start; flex-shrink: 0;
}
.ns-switch.on { background: var(--primary); justify-content: flex-end; }
.ns-switch-thumb {
  width: 20px; height: 20px; border-radius: 50%;
  background: #ffffff; box-shadow: 0 1px 2px rgba(0, 0, 0, 0.16);
}
`;

// ============================================================================
// Poster Page Assembly
// ============================================================================

function buildPosterHtml(form, slide) {
  const isPhone = form === "phone";
  const isPad = form === "pad";

  const watermarkSvg = brandLogo(520, "#3f8336", 12);

  let formCss = "";
  let stageHtml = "";

  if (isPhone) {
    formCss = `
      .poster { padding: 76px 56px 52px; justify-content: space-between; }
      .editorial { gap: 16px; margin-bottom: 14px; }
      .eyebrow-pill { font-size: 21px; padding: 8px 20px 8px 10px; }
      .headline { font-size: 74px; }
      .subtitle { font-size: 29px; max-width: 880px; }
      .chip { font-size: 20px; padding: 8px 18px; }
      .poster-watermark { top: -120px; right: -150px; }
    `;
    stageHtml = `<div class="stage">
      <div class="phone-chassis">
        <div class="phone-bezel">
          <div class="phone-viewport">
            <div class="phone-scale">${renderPhoneScreen(slide.num)}</div>
          </div>
        </div>
      </div>
    </div>`;
  } else if (isPad) {
    formCss = `
      .poster { padding: 48px 72px 42px; justify-content: space-between; }
      .editorial { gap: 12px; }
      .eyebrow-pill { font-size: 18px; padding: 6px 18px 6px 9px; }
      .headline { font-size: 58px; }
      .subtitle { font-size: 24px; }
      .poster-watermark { top: -140px; right: -110px; }
    `;
    stageHtml = `<div class="stage">
      <div class="pad-chassis">
        <div class="pad-bezel">
          <div class="pad-cam"></div>
          <div class="pad-viewport">
            <div class="pad-scale">${renderWideScreen(slide.num, false)}</div>
          </div>
        </div>
      </div>
    </div>`;
  } else {
    formCss = `
      .poster { padding: 38px 72px 26px; justify-content: space-between; }
      .editorial { gap: 10px; }
      .eyebrow-pill { font-size: 16px; padding: 5px 16px 5px 8px; }
      .headline { font-size: 50px; }
      .subtitle { font-size: 21px; }
      .poster-watermark { top: -160px; right: -90px; }
    `;
    stageHtml = `<div class="stage">
      <div class="pc-stage-wrap">
        <div class="pc-window">
          <div class="pc-scale">${renderWideScreen(slide.num, true)}</div>
        </div>
        <div class="pc-dock">
          <div class="dock-dot">${appIcon("globe", 15, "#6b7280")}</div>
          <div class="dock-dot">${appIcon("folder", 15, "#6b7280")}</div>
          <div class="dock-active">${appIconTile(32, 9, 20)}</div>
          <div class="dock-dot">${appIcon("server", 15, "#6b7280")}</div>
          <div class="dock-dot">${appIcon("settings", 15, "#6b7280")}</div>
        </div>
      </div>
    </div>`;
  }

  return `<!doctype html>
<html lang="zh-CN">
<head>
<meta charset="utf-8">
<style>${BASE_CSS}${formCss}</style>
</head>
<body>
  <div class="poster" style="background:${slide.bg};">
    <div class="poster-grid"></div>
    <div class="poster-orb" style="width:680px;height:680px;top:-180px;left:-140px;background:${slide.orb1};"></div>
    <div class="poster-orb" style="width:620px;height:620px;bottom:-160px;right:-120px;background:${slide.orb2};"></div>
    <div class="poster-watermark">${watermarkSvg}</div>

    <div class="editorial">
      <div class="eyebrow-pill">
        ${appIconTile(isPhone ? 30 : 26, 8, isPhone ? 19 : 16)}
        <span>NearSend</span>
        <span class="eyebrow-dot"></span>
        <span class="eyebrow-tag">${slide.tag[form]}</span>
      </div>
      <h1 class="headline">${slide.headline}</h1>
      <p class="subtitle">${slide.sub[form]}</p>
      ${
        isPhone
          ? `<div class="chips">${slide.chips.map((c) => `<span class="chip">${c}</span>`).join("")}</div>`
          : ""
      }
    </div>

    ${stageHtml}
  </div>
</body>
</html>`;
}

// ============================================================================
// Headless Chrome Screenshot Runner
// ============================================================================

const TARGETS = [
  { form: "phone", width: 1080, height: 1920 },
  { form: "pad", width: 1920, height: 1280 },
  { form: "pc", width: 1920, height: 1080 },
];

const generated = [];
try {
  for (const target of TARGETS) {
    for (const slide of SLIDES) {
      const html = buildPosterHtml(target.form, slide);
      // Keep store screenshots evergreen (no hard-coded version labels)
      if (/\b(?:v|version\s*)\d+\.\d+/i.test(html)) {
        throw new Error(
          `Unexpected version string detected in ${target.form}/${slide.slug}`,
        );
      }
      const htmlPath = path.join(TMP_HTML, `${target.form}-${slide.slug}.html`);
      const pngPath = path.join(OUT_ROOT, target.form, `${slide.slug}.png`);
      fs.writeFileSync(htmlPath, html, "utf8");
      execFileSync(
        CHROME,
        [
          "--headless=new",
          "--disable-gpu",
          "--hide-scrollbars",
          "--force-device-scale-factor=1",
          `--window-size=${target.width},${target.height}`,
          `--screenshot=${pngPath}`,
          `file://${htmlPath}`,
        ],
        { stdio: "pipe" },
      );
      generated.push({ pngPath, expected: `${target.width}x${target.height}` });
      console.log(
        `Rendered ${path.relative(REPO_ROOT, pngPath)} (${target.width}x${target.height})`,
      );
    }
  }
  console.log(`Done: ${generated.length} posters generated.`);
} finally {
  fs.rmSync(TMP_HTML, { recursive: true, force: true });
}
