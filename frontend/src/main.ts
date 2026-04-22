const api = (path: string) => path;

type MibNode = {
  name: string;
  oid: string;
  children: MibNode[];
  expanded: boolean;
};

const ip = document.getElementById("ip") as HTMLInputElement;
const community = document.getElementById("community") as HTMLInputElement;
const mibDir = document.getElementById("mibDir") as HTMLInputElement;
const mibName = document.getElementById("mibName") as HTMLInputElement;
const loadBtn = document.getElementById("loadBtn")!;
const walkBtn = document.getElementById("walkBtn") as HTMLButtonElement;
const treeEl = document.getElementById("tree")!;
const oidOut = document.getElementById("oidOut")!;
const nameOut = document.getElementById("nameOut")!;
const output = document.getElementById("output")!;
const status = document.getElementById("status")!;

const LS_MIB = "micromib_mib_dir";
if (!mibDir.value) {
  mibDir.value = localStorage.getItem(LS_MIB) || "";
  mibDir.placeholder = "~/.snmp/mibs";
}
mibDir.addEventListener("change", () => {
  if (mibDir.value) localStorage.setItem(LS_MIB, mibDir.value);
});

let tree: MibNode[] = [];
let selectedOid = "";
let selectedName = "";

function setStatus(s: string) {
  status.textContent = s;
}

function updateSelection() {
  if (selectedOid) {
    oidOut.textContent = selectedOid;
    nameOut.textContent = selectedName;
    walkBtn.disabled = false;
  } else {
    oidOut.textContent = "(none)";
    nameOut.textContent = "";
    walkBtn.disabled = true;
  }
}

loadBtn.addEventListener("click", async () => {
  setStatus("Loading MIB…");
  const dir = mibDir.value.trim();
  if (dir) localStorage.setItem(LS_MIB, dir);
  try {
    const r = await fetch(api("/api/mib/tree"), {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({
        mib_dir: dir,
        mib_name: mibName.value.trim(),
      }),
    });
    const j = (await r.json()) as {
      error?: string;
      tree?: MibNode[] | null;
      node_count?: number;
    };
    if (j.error) {
      output.textContent = j.error;
      tree = [];
      setStatus("Load failed");
    } else {
      tree = j.tree || [];
      setStatus(`Loaded ${j.node_count ?? 0} nodes`);
    }
  } catch (e) {
    output.textContent = String(e);
    setStatus("Request failed");
  }
  selectedOid = "";
  selectedName = "";
  updateSelection();
  renderTree();
});

function renderNode(n: MibNode, path: number[], depth: number): string {
  const hasCh = n.children && n.children.length > 0;
  const pad = "  ".repeat(depth);
  const isSel = n.oid === selectedOid;
  const tkey = path.join("_");
  let html = `<div class="node-row" style="padding-left:${pad.length * 2}px" data-oid="${escapeAttr(n.oid)}" data-name="${escapeAttr(n.name)}">`;
  if (hasCh) {
    const icon = n.expanded ? "▼" : "▶";
    html += `<span class="toggle" data-path="${tkey}">${icon}</span>`;
  } else {
    html += `<span class="toggle" style="visibility:hidden"> </span>`;
  }
  html += `<span class="label${isSel ? " sel" : ""}" data-oid="${escapeAttr(
    n.oid,
  )}" data-name="${escapeAttr(n.name)}" title="${escapeAttr(
    n.oid,
  )}">${escapeHtml(n.name)}</span></div>`;
  if (hasCh && n.expanded) {
    n.children.forEach((c, i) => {
      html += renderNode(c, [...path, i], depth + 1);
    });
  }
  return html;
}

function escapeHtml(s: string) {
  return s
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;");
}
function escapeAttr(s: string) {
  return escapeHtml(s).replaceAll('"', "&quot;");
}

function toggleByPath(tkey: string) {
  const segs = tkey.split("_").map((s) => parseInt(s, 10));
  if (segs.length === 0) return;
  let n: MibNode = tree[segs[0]];
  for (let i = 1; i < segs.length; i++) {
    if (!n) return;
    n = n.children[segs[i]];
  }
  if (n) n.expanded = !n.expanded;
}

function renderTree() {
  const html = tree
    .map((n, i) => renderNode(n, [i], 0))
    .join("");
  treeEl.innerHTML = html || "<em class='muted'>No tree (Load MIB first)</em>";
  treeEl.querySelectorAll(".toggle").forEach((el) => {
    el.addEventListener("click", (e) => {
      e.stopPropagation();
      const path = (el as HTMLElement).dataset.path || "";
      if (path) {
        toggleByPath(path);
        renderTree();
      }
    });
  });
  treeEl.querySelectorAll(".label").forEach((el) => {
    el.addEventListener("click", (e) => {
      e.stopPropagation();
      const t = e.currentTarget as HTMLElement;
      selectedOid = t.dataset.oid || "";
      selectedName = t.dataset.name || "";
      updateSelection();
      renderTree();
    });
  });
}

walkBtn.addEventListener("click", async () => {
  if (!selectedOid) return;
  setStatus("Walking…");
  const dir = mibDir.value.trim();
  try {
    const r = await fetch(api("/api/snmp/walk"), {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({
        ip: ip.value.trim(),
        community: community.value.trim() || "public",
        mib_dir: dir,
        mib_name: mibName.value.trim(),
        oid: selectedOid,
      }),
    });
    const j = (await r.json()) as {
      error?: string;
      stdout?: string;
      stderr?: string;
      success?: boolean;
      duration_ms?: number;
      line_count?: number;
    };
    if (r.status >= 400 && j.error) {
      output.textContent = "Error: " + j.error;
      setStatus("Walk failed");
      return;
    }
    const lines = j.line_count ?? (j.stdout ? j.stdout.split("\n").length : 0);
    const head = `lines: ${lines}  duration: ${j.duration_ms ?? "?"}ms  success: ${
      j.success ?? r.ok
    }\n\n`;
    const errPart =
      j.stderr && !(j.success ?? true) ? "STDERR:\n" + j.stderr + "\n\n" : "";
    output.textContent = head + errPart + (j.stdout || "");
    setStatus((j.success ?? r.ok) ? "Walk done" : "Walk completed (check output)");
  } catch (e) {
    output.textContent = String(e);
    setStatus("Request failed");
  }
});

updateSelection();
setStatus("Ready — enter MIB name and click Load");
renderTree();
