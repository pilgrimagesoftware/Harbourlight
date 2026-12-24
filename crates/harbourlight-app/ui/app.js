const invoke = window.__TAURI__.core.invoke;

const form = document.getElementById("create-form");
const formHeading = document.getElementById("form-heading");
const presetField = document.getElementById("preset-field");
const presetSelect = document.getElementById("app-preset");
const nameInput = document.getElementById("app-name");
const urlInput = document.getElementById("app-url");
const iconInput = document.getElementById("app-icon");
const useFaviconInput = document.getElementById("use-favicon");
const appThemeSelect = document.getElementById("app-theme");
const themeSelect = document.getElementById("theme-select");
const editHint = document.getElementById("edit-hint");
const createBtn = document.getElementById("create-btn");
const cancelEditBtn = document.getElementById("cancel-edit-btn");
const statusEl = document.getElementById("form-status");
const listEl = document.getElementById("apps-list");
const refreshBtn = document.getElementById("refresh-btn");
const outputDirEl = document.getElementById("output-dir");
const checkUpdatesBtn = document.getElementById("check-updates-btn");
const updateSettingsBtn = document.getElementById("update-settings-btn");
const updateSettingsPanel = document.getElementById("update-settings-panel");
const autoCheckUpdatesInput = document.getElementById("auto-check-updates");
const updateFrequencySelect = document.getElementById("update-frequency");
const updateSettingsStatus = document.getElementById("update-settings-status");
const updateBanner = document.getElementById("update-banner");
const updateBannerTitle = document.getElementById("update-banner-title");
const updateBannerDetail = document.getElementById("update-banner-detail");
const updateCommandEl = document.getElementById("update-command");
const copyUpgradeBtn = document.getElementById("copy-upgrade-btn");
const openReleaseBtn = document.getElementById("open-release-btn");
const dismissUpdateBtn = document.getElementById("dismiss-update-btn");

let latestReleaseUrl = "";
let latestUpgradeCommand = "";
let editingProfileId = null;

function defaultIconPlaceholder() {
  return editingProfileId ? "Leave blank to keep current icon" : "/path/to/icon.png or .icns";
}

function exitEditMode() {
  editingProfileId = null;
  form.reset();
  formHeading.textContent = "New web app";
  createBtn.textContent = "Create app";
  cancelEditBtn.hidden = true;
  editHint.hidden = true;
  presetField.hidden = false;
  iconInput.disabled = false;
  iconInput.placeholder = defaultIconPlaceholder();
}

function enterEditMode(app) {
  editingProfileId = app.profile_id;
  formHeading.textContent = "Edit web app";
  createBtn.textContent = "Save changes";
  cancelEditBtn.hidden = false;
  editHint.hidden = false;
  presetField.hidden = true;
  nameInput.value = app.name;
  urlInput.value = app.url;
  appThemeSelect.value = app.theme || "system";
  iconInput.value = "";
  useFaviconInput.checked = false;
  iconInput.disabled = false;
  iconInput.placeholder = defaultIconPlaceholder();
  setStatus(`Editing ${app.name}.`);
  nameInput.focus();
}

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

    const editBtn = document.createElement("button");
    editBtn.type = "button";
    editBtn.className = "btn ghost";
    editBtn.textContent = "Edit";
    editBtn.addEventListener("click", () => enterEditMode(app));

    const deleteBtn = document.createElement("button");
    deleteBtn.type = "button";
    deleteBtn.className = "btn danger";
    deleteBtn.textContent = "Remove";
    deleteBtn.addEventListener("click", async () => {
      try {
        await invoke("delete_app", { profileId: app.profile_id });
        if (editingProfileId === app.profile_id) {
          exitEditMode();
        }
        setStatus(`Removed ${app.name}.`);
        await refresh();
      } catch (err) {
        setStatus(String(err), true);
      }
    });

    actions.append(launchBtn, editBtn, deleteBtn);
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

cancelEditBtn.addEventListener("click", () => {
  exitEditMode();
  setStatus("Edit cancelled.");
});

useFaviconInput.addEventListener("change", () => {
  iconInput.disabled = useFaviconInput.checked;
  if (useFaviconInput.checked) {
    iconInput.placeholder = "Fetches the site's favicon on save";
  } else {
    iconInput.placeholder = defaultIconPlaceholder();
  }
});

form.addEventListener("submit", async (event) => {
  event.preventDefault();
  createBtn.disabled = true;
  cancelEditBtn.disabled = true;
  const isEditing = Boolean(editingProfileId);
  const verb = isEditing ? "Saving" : "Creating";
  setStatus(
    useFaviconInput.checked ? `Fetching favicon and ${verb.toLowerCase()} app…` : `${verb} app…`
  );
  try {
    const iconPath = iconInput.value.trim();
    const payload = {
      name: nameInput.value.trim(),
      url: urlInput.value.trim(),
      iconPath: useFaviconInput.checked ? null : iconPath || null,
      theme: appThemeSelect.value,
      useFavicon: useFaviconInput.checked,
    };
    const saved = isEditing
      ? await invoke("update_app", { profileId: editingProfileId, ...payload })
      : await invoke("create_app", payload);
    exitEditMode();
    setStatus(isEditing ? `Updated ${saved.name}.` : `Created ${saved.name}.`);
    await refresh();
  } catch (err) {
    setStatus(String(err), true);
  } finally {
    createBtn.disabled = false;
    cancelEditBtn.disabled = false;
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

function showUpdateBanner(info) {
  latestReleaseUrl = info.release_url;
  latestUpgradeCommand = info.upgrade_command || "";
  updateBannerTitle.textContent = `Harbourlight v${info.latest_version} is available`;
  updateBannerDetail.textContent = `(installed: v${info.current_version}).`;
  if (latestUpgradeCommand) {
    updateCommandEl.textContent = latestUpgradeCommand;
    updateCommandEl.hidden = false;
    copyUpgradeBtn.hidden = false;
  } else {
    updateCommandEl.hidden = true;
    copyUpgradeBtn.hidden = true;
  }
  updateBanner.hidden = false;
}

async function checkForUpdates(force) {
  if (force) {
    checkUpdatesBtn.disabled = true;
    setStatus("Checking for updates…");
  }
  try {
    const result = await invoke("check_for_updates", { force });
    if (!result) {
      return;
    }
    if (result.update_available) {
      showUpdateBanner(result);
      if (force) {
        setStatus(`Update available: v${result.latest_version}.`);
      }
    } else {
      updateBanner.hidden = true;
      if (force) {
        setStatus(`Harbourlight is up to date (v${result.current_version}).`);
      }
    }
  } catch (err) {
    if (force) {
      setStatus(`Update check failed: ${err}`, true);
    }
  } finally {
    if (force) {
      checkUpdatesBtn.disabled = false;
    }
  }
}

function applyUpdatePreferences(prefs) {
  autoCheckUpdatesInput.checked = Boolean(prefs.auto_check_updates);
  updateFrequencySelect.value = prefs.update_check_frequency || "daily";
  updateFrequencySelect.disabled = !autoCheckUpdatesInput.checked;
}

function setUpdateSettingsStatus(message, isError = false) {
  updateSettingsStatus.textContent = message;
  updateSettingsStatus.className = isError ? "status error" : "status";
}

async function saveUpdatePreferences() {
  updateFrequencySelect.disabled = !autoCheckUpdatesInput.checked;
  try {
    const saved = await invoke("set_update_preferences", {
      autoCheckUpdates: autoCheckUpdatesInput.checked,
      updateCheckFrequency: updateFrequencySelect.value,
    });
    applyUpdatePreferences(saved);
    setUpdateSettingsStatus(
      saved.auto_check_updates
        ? `Automatic checks: ${saved.update_check_frequency}.`
        : "Automatic checks disabled."
    );
  } catch (err) {
    setUpdateSettingsStatus(String(err), true);
  }
}

updateSettingsBtn.addEventListener("click", () => {
  const expanded = updateSettingsPanel.hidden;
  updateSettingsPanel.hidden = !expanded;
  updateSettingsBtn.setAttribute("aria-expanded", String(expanded));
});
autoCheckUpdatesInput.addEventListener("change", saveUpdatePreferences);
updateFrequencySelect.addEventListener("change", saveUpdatePreferences);

checkUpdatesBtn.addEventListener("click", () => checkForUpdates(true));
dismissUpdateBtn.addEventListener("click", () => {
  updateBanner.hidden = true;
});
openReleaseBtn.addEventListener("click", async () => {
  if (!latestReleaseUrl) {
    return;
  }
  try {
    await invoke("open_release_url", { url: latestReleaseUrl });
  } catch (err) {
    setStatus(String(err), true);
  }
});
copyUpgradeBtn.addEventListener("click", async () => {
  if (!latestUpgradeCommand) {
    return;
  }
  try {
    await navigator.clipboard.writeText(latestUpgradeCommand);
    setStatus("Copied Homebrew upgrade command.");
  } catch (err) {
    setStatus(`Could not copy command: ${err}`, true);
  }
});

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
  try {
    const prefs = await invoke("get_update_preferences");
    applyUpdatePreferences(prefs);
  } catch {
    applyUpdatePreferences({ auto_check_updates: true, update_check_frequency: "daily" });
  }
  await refresh();
  if (autoCheckUpdatesInput.checked) {
    checkForUpdates(false);
  }
})();
