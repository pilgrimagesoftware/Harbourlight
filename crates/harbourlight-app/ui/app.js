const invoke = window.__TAURI__.core.invoke;

const form = document.getElementById("create-form");
const presetSelect = document.getElementById("app-preset");
const nameInput = document.getElementById("app-name");
const urlInput = document.getElementById("app-url");
const iconInput = document.getElementById("app-icon");
const appThemeSelect = document.getElementById("app-theme");
const themeSelect = document.getElementById("theme-select");
const createBtn = document.getElementById("create-btn");
const statusEl = document.getElementById("form-status");
const listEl = document.getElementById("apps-list");
const refreshBtn = document.getElementById("refresh-btn");
const outputDirEl = document.getElementById("output-dir");

let presetById = new Map();

function renderPresets(presets) {
  presetById = new Map();
  const groups = new Map();
  for (const preset of presets) {
    presetById.set(preset.id, preset);
    if (!groups.has(preset.category)) {
      groups.set(preset.category, []);
    }
    groups.get(preset.category).push(preset);
  }
  presetSelect.innerHTML = "";
  const placeholder = document.createElement("option");
  placeholder.value = "";
  placeholder.textContent = "Choose a preset…";
  presetSelect.appendChild(placeholder);
  for (const [category, items] of groups) {
    const group = document.createElement("optgroup");
    group.label = category;
    for (const preset of items) {
      const option = document.createElement("option");
      option.value = preset.id;
      option.textContent = preset.name;
      group.appendChild(option);
    }
    presetSelect.appendChild(group);
  }
}

presetSelect.addEventListener("change", () => {
  const preset = presetById.get(presetSelect.value);
  if (!preset) {
    return;
  }
  nameInput.value = preset.name;
  urlInput.value = preset.url;
  setStatus(`Prefilled ${preset.name}. Adjust the name or URL if needed.`);
  nameInput.focus();
});

function applyTheme(theme) {
  if (theme === "light" || theme === "dark") {
    document.documentElement.dataset.theme = theme;
  } else {
    delete document.documentElement.dataset.theme;
  }
  themeSelect.value = theme;
}

function setStatus(message, isError = false) {
  statusEl.textContent = message;
  statusEl.className = isError ? "status error" : "status";
}

function renderApps(apps) {
  listEl.innerHTML = "";
  if (!apps.length) {
    const empty = document.createElement("div");
    empty.className = "empty";
    empty.textContent =
      "No web apps yet. Add one on the left to give it its own space on your desktop.";
    listEl.appendChild(empty);
    return;
  }

  for (const app of apps) {
    const card = document.createElement("div");
    card.className = "app-card";

    const meta = document.createElement("div");
    meta.className = "app-meta";

    const title = document.createElement("p");
    title.className = "app-name";
    title.textContent = app.name;

    const url = document.createElement("p");
    url.className = "app-url";
    url.textContent = app.url;

    meta.append(title, url);
    if (!app.exists) {
      const missing = document.createElement("p");
      missing.className = "app-missing";
      missing.textContent = "Bundle not found on disk — you can remove this entry.";
      meta.appendChild(missing);
    }

    const actions = document.createElement("div");
    actions.className = "app-actions";

    const launchBtn = document.createElement("button");
    launchBtn.type = "button";
    launchBtn.className = "btn primary";
    launchBtn.textContent = "Launch";
    launchBtn.disabled = !app.exists;
    launchBtn.addEventListener("click", async () => {
      try {
        await invoke("launch_app", { profileId: app.profile_id });
        setStatus(`Launched ${app.name}.`);
      } catch (err) {
        setStatus(String(err), true);
      }
    });

    const deleteBtn = document.createElement("button");
    deleteBtn.type = "button";
    deleteBtn.className = "btn danger";
    deleteBtn.textContent = "Remove";
    deleteBtn.addEventListener("click", async () => {
      try {
        await invoke("delete_app", { profileId: app.profile_id });
        setStatus(`Removed ${app.name}.`);
        await refresh();
      } catch (err) {
        setStatus(String(err), true);
      }
    });

    actions.append(launchBtn, deleteBtn);
    card.append(meta, actions);
    listEl.appendChild(card);
  }
}

async function refresh() {
  try {
    const apps = await invoke("list_apps");
    renderApps(apps);
  } catch (err) {
    setStatus(String(err), true);
  }
}

form.addEventListener("submit", async (event) => {
  event.preventDefault();
  createBtn.disabled = true;
  setStatus("Creating app…");
  try {
    const iconPath = iconInput.value.trim();
    const created = await invoke("create_app", {
      name: nameInput.value.trim(),
      url: urlInput.value.trim(),
      iconPath: iconPath || null,
      theme: appThemeSelect.value,
    });
    form.reset();
    setStatus(`Created ${created.name}.`);
    await refresh();
  } catch (err) {
    setStatus(String(err), true);
  } finally {
    createBtn.disabled = false;
  }
});

themeSelect.addEventListener("change", async () => {
  try {
    const saved = await invoke("set_theme", { theme: themeSelect.value });
    applyTheme(saved);
  } catch (err) {
    setStatus(String(err), true);
  }
});

refreshBtn.addEventListener("click", refresh);

(async () => {
  try {
    const savedTheme = await invoke("get_theme");
    applyTheme(savedTheme);
  } catch {
    applyTheme("system");
  }
  try {
    const dir = await invoke("default_output_dir");
    outputDirEl.textContent = `Saves to ${dir}`;
  } catch {
    outputDirEl.textContent = "";
  }
  try {
    const presets = await invoke("list_presets");
    renderPresets(presets);
  } catch {
    presetSelect.closest("label").hidden = true;
  }
  await refresh();
})();
