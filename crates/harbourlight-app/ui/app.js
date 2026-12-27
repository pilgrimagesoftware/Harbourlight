const invoke = window.__TAURI__.core.invoke;

const form = document.getElementById("create-form");
const presetSelect = document.getElementById("app-preset");
const nameInput = document.getElementById("app-name");
const urlInput = document.getElementById("app-url");
const iconInput = document.getElementById("app-icon");
const useFaviconInput = document.getElementById("use-favicon");
const appThemeSelect = document.getElementById("app-theme");
const themeSelect = document.getElementById("theme-select");
const createBtn = document.getElementById("create-btn");
const editDialog = document.getElementById("edit-dialog");
const editHeading = document.getElementById("edit-heading");
const editForm = document.getElementById("edit-form");
const editNameInput = document.getElementById("edit-name");
const editUrlInput = document.getElementById("edit-url");
const editIconInput = document.getElementById("edit-icon");
const editUseFaviconInput = document.getElementById("edit-use-favicon");
const editThemeSelect = document.getElementById("edit-theme");
const saveEditBtn = document.getElementById("save-edit-btn");
const cancelEditBtn = document.getElementById("cancel-edit-btn");
const editStatusEl = document.getElementById("edit-status");
const removeDialog = document.getElementById("confirm-remove-dialog");
const removeHeading = document.getElementById("remove-heading");
const removeMessage = document.getElementById("remove-message");
const removePathEl = document.getElementById("remove-path");
const confirmRemoveBtn = document.getElementById("confirm-remove-btn");
const cancelRemoveBtn = document.getElementById("cancel-remove-btn");
const removeStatusEl = document.getElementById("remove-status");
const statusEl = document.getElementById("form-status");
const listEl = document.getElementById("apps-list");
const updateBar = document.getElementById("update-bar");
const updateCount = document.getElementById("update-count");
const updateSelectedBtn = document.getElementById("update-selected-btn");
const updateAllBtn = document.getElementById("update-all-btn");
const updateStatus = document.getElementById("update-status");
const updateDialog = document.getElementById("confirm-update-dialog");
const updateDialogMessage = document.getElementById("update-dialog-message");
const cancelUpdateBtn = document.getElementById("cancel-update-btn");
// Mirrors MAX_REBUILD_BATCH in src/outdated.rs.
const UPDATE_BATCH_SIZE = 256;
const MAX_FAILURES_LISTED = 3;
const selectedForUpdate = new Set();
let outdatedIds = [];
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
let removingApp = null;
let removingInProgress = false;

function setRemoveStatus(message, isError = false) {
  removeStatusEl.textContent = message;
  removeStatusEl.className = isError ? "status error" : "status";
}

function closeRemoveDialog(force = false) {
  if (removingInProgress && !force) {
    return;
  }
  removingApp = null;
  setRemoveStatus("");
  confirmRemoveBtn.disabled = false;
  cancelRemoveBtn.disabled = false;
  confirmRemoveBtn.textContent = "Remove";
  if (removeDialog.open) {
    removeDialog.close();
  }
}

function openRemoveDialog(app) {
  removingApp = app;
  removeHeading.textContent = `Remove “${app.name}”?`;
  if (app.exists) {
    removeMessage.textContent =
      "This removes the entry from Harbourlight and deletes the app bundle from disk.";
    removePathEl.textContent = app.app_path;
    removePathEl.hidden = false;
  } else {
    removeMessage.textContent =
      "This removes the entry from Harbourlight. The app bundle is already missing from disk.";
    removePathEl.textContent = "";
    removePathEl.hidden = true;
  }
  setRemoveStatus("");
  confirmRemoveBtn.disabled = false;
  cancelRemoveBtn.disabled = false;
  confirmRemoveBtn.textContent = "Remove";
  removeDialog.showModal();
  cancelRemoveBtn.focus();
}

function setEditStatus(message, isError = false) {
  editStatusEl.textContent = message;
  editStatusEl.className = isError ? "status error" : "status";
}

function closeEditDialog() {
  editingProfileId = null;
  editForm.reset();
  editIconInput.disabled = false;
  editIconInput.placeholder = "Leave blank to keep current icon";
  setEditStatus("");
  if (editDialog.open) {
    editDialog.close();
  }
}

function openEditDialog(app) {
  editingProfileId = app.profile_id;
  editHeading.textContent = `Edit “${app.name}”`;
  editNameInput.value = app.name;
  editUrlInput.value = app.url;
  editThemeSelect.value = app.theme || "system";
  editIconInput.value = "";
  editUseFaviconInput.checked = false;
  editIconInput.disabled = false;
  editIconInput.placeholder = "Leave blank to keep current icon";
  setEditStatus("");
  editDialog.showModal();
  editNameInput.focus();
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

// `announce: false` silences the live region for text that focus already reads.
function setUpdateStatus(message, isError = false, announce = true) {
  updateStatus.textContent = message;
  updateStatus.setAttribute("role", isError ? "alert" : "status");
  if (announce) {
    updateStatus.removeAttribute("aria-live");
  } else {
    updateStatus.setAttribute("aria-live", "off");
  }
  updateStatus.className = isError ? "status update-status error" : "status update-status";
}

function renderUpdateBar() {
  updateBar.hidden = outdatedIds.length === 0;
  const n = outdatedIds.length;
  updateCount.textContent = `${n} ${n === 1 ? "app is" : "apps are"} out of date.`;
  updateSelectedBtn.disabled = selectedForUpdate.size === 0;
  updateSelectedBtn.textContent = selectedForUpdate.size
    ? `Update selected (${selectedForUpdate.size})`
    : "Update selected";
}

function setListBusy(busy) {
  const controls = document.querySelectorAll(
    "#apps-list button, #apps-list input, #update-bar button, #refresh-btn",
  );
  for (const el of controls) {
    el.disabled = busy;
  }
  listEl.setAttribute("aria-busy", String(busy));
}

function summariseOutcomes(outcomes) {
  const failed = outcomes.filter((o) => o.error);
  const updated = outcomes.length - failed.length;
  const lines = [`Updated ${updated}; ${failed.length} failed:`];
  for (const o of failed.slice(0, MAX_FAILURES_LISTED)) {
    lines.push(`${o.name ?? o.profile_id}: ${o.error}`);
  }
  if (failed.length > MAX_FAILURES_LISTED) {
    lines.push(`…and ${failed.length - MAX_FAILURES_LISTED} more.`);
  }
  return lines.join("\n");
}

// Keeps the outcomes of finished chunks if a later chunk throws.
async function rebuildInChunks(ids) {
  const outcomes = [];
  try {
    for (let i = 0; i < ids.length; i += UPDATE_BATCH_SIZE) {
      const chunk = ids.slice(i, i + UPDATE_BATCH_SIZE);
      if (ids.length > UPDATE_BATCH_SIZE) {
        setUpdateStatus(`Updating ${i + 1}–${i + chunk.length} of ${ids.length}…`, false, false);
      }
      outcomes.push(...(await invoke("rebuild_outdated_apps", { profileIds: chunk })));
    }
  } catch (error) {
    return { outcomes, error };
  }
  return { outcomes };
}

async function updateApps(ids) {
  if (!ids.length) {
    return;
  }
  setListBusy(true);
  // Disabling the buttons below drops focus to <body>; park it on the status.
  updateStatus.focus();
  setUpdateStatus(`Updating ${ids.length} ${ids.length === 1 ? "app" : "apps"}…`, false, false);
  const { outcomes, error } = await rebuildInChunks(ids);
  for (const o of outcomes) {
    if (!o.error) {
      selectedForUpdate.delete(o.profile_id);
    }
  }
  if (error) {
    const ok = outcomes.filter((o) => !o.error).length;
    const failures = outcomes.some((o) => o.error) ? `\n${summariseOutcomes(outcomes)}` : "";
    setUpdateStatus(`Updated ${ok} of ${ids.length}; stopped: ${error}${failures}`, true);
  } else if (outcomes.some((o) => o.error)) {
    setUpdateStatus(summariseOutcomes(outcomes), true);
  } else {
    setUpdateStatus(`Updated ${outcomes.length} ${outcomes.length === 1 ? "app" : "apps"}.`);
  }
  try {
    await refresh();
  } catch (err) {
    setUpdateStatus(`Updated, but the list could not be refreshed: ${err}`, true);
  } finally {
    setListBusy(false);
    renderUpdateBar();
    const firstBarButton = updateBar.querySelector("button:not(:disabled)");
    if (updateBar.hidden) {
      refreshBtn.focus();
    } else {
      // Focus a control, not the status, so the live region is the only announcement.
      (firstBarButton ?? updateStatus).focus();
    }
  }
}

function confirmUpdateAll(count) {
  updateDialogMessage.textContent =
    `Rebuild ${count} apps in place? Each keeps its name, URL, icon and saved logins.`;
  return new Promise((resolve) => {
    updateDialog.addEventListener("close", () => resolve(updateDialog.returnValue === "confirm"), {
      once: true,
    });
    updateDialog.returnValue = "";
    updateDialog.showModal();
    cancelUpdateBtn.focus();
  });
}

updateSelectedBtn.addEventListener("click", () => updateApps([...selectedForUpdate]));
updateAllBtn.addEventListener("click", async () => {
  const ids = [...outdatedIds];
  if (ids.length > 1 && !(await confirmUpdateAll(ids.length))) {
    updateAllBtn.focus();
    return;
  }
  updateApps(ids);
});

function renderApps(apps) {
  listEl.innerHTML = "";
  outdatedIds = apps.filter((a) => a.outdated).map((a) => a.profile_id);
  for (const id of [...selectedForUpdate]) {
    if (!outdatedIds.includes(id)) {
      selectedForUpdate.delete(id);
    }
  }
  renderUpdateBar();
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
    if (app.outdated) {
      const badge = document.createElement("p");
      badge.className = "app-outdated";
      badge.id = `outdated-${app.profile_id}`;
      badge.textContent = "Out of date — rebuild to use the latest runtime.";
      meta.appendChild(badge);
    }
    if (!app.exists) {
      const missing = document.createElement("p");
      missing.className = "app-missing";
      missing.textContent =
        "Bundle not found on disk — you can recreate it or remove this entry.";
      meta.appendChild(missing);
    }

    const actions = document.createElement("div");
    actions.className = "app-actions";

    if (app.exists) {
      const launchBtn = document.createElement("button");
      launchBtn.type = "button";
      launchBtn.className = "btn primary";
      launchBtn.textContent = "Launch";
      launchBtn.addEventListener("click", async () => {
        try {
          await invoke("launch_app", { profileId: app.profile_id });
          setStatus(`Launched ${app.name}.`);
        } catch (err) {
          setStatus(String(err), true);
        }
      });
      actions.appendChild(launchBtn);
    } else {
      const recreateBtn = document.createElement("button");
      recreateBtn.type = "button";
      recreateBtn.className = "btn primary";
      recreateBtn.textContent = "Recreate";
      recreateBtn.addEventListener("click", async () => {
        recreateBtn.disabled = true;
        recreateBtn.textContent = "Recreating…";
        setStatus(`Recreating ${app.name}…`);
        try {
          const recreated = await invoke("recreate_app", { profileId: app.profile_id });
          setStatus(`Recreated ${recreated.name}.`);
          await refresh();
        } catch (err) {
          setStatus(String(err), true);
          recreateBtn.disabled = false;
          recreateBtn.textContent = "Recreate";
        }
      });
      actions.appendChild(recreateBtn);
    }

    const editBtn = document.createElement("button");
    editBtn.type = "button";
    editBtn.className = "btn ghost";
    editBtn.textContent = "Edit";
    editBtn.addEventListener("click", () => openEditDialog(app));

    const deleteBtn = document.createElement("button");
    deleteBtn.type = "button";
    deleteBtn.className = "btn danger";
    deleteBtn.textContent = "Remove";
    deleteBtn.addEventListener("click", () => openRemoveDialog(app));

    actions.append(editBtn, deleteBtn);
    if (app.outdated) {
      const box = document.createElement("input");
      box.type = "checkbox";
      box.className = "app-select";
      box.setAttribute("aria-label", `Select ${app.name} for update`);
      box.setAttribute("aria-describedby", `outdated-${app.profile_id}`);
      box.checked = selectedForUpdate.has(app.profile_id);
      box.addEventListener("change", () => {
        if (box.checked) {
          selectedForUpdate.add(app.profile_id);
        } else {
          selectedForUpdate.delete(app.profile_id);
        }
        renderUpdateBar();
      });
      card.append(box);
    }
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
  closeEditDialog();
});

editDialog.addEventListener("cancel", (event) => {
  event.preventDefault();
  closeEditDialog();
});

cancelRemoveBtn.addEventListener("click", () => closeRemoveDialog());

removeDialog.addEventListener("cancel", (event) => {
  event.preventDefault();
  closeRemoveDialog();
});

confirmRemoveBtn.addEventListener("click", async () => {
  if (!removingApp || removingInProgress) {
    return;
  }
  const target = removingApp;
  removingInProgress = true;
  confirmRemoveBtn.disabled = true;
  cancelRemoveBtn.disabled = true;
  confirmRemoveBtn.textContent = "Removing…";
  setRemoveStatus(`Removing ${target.name}…`);
  try {
    await invoke("delete_app", { profileId: target.profile_id });
    if (editingProfileId === target.profile_id) {
      closeEditDialog();
    }
    removingInProgress = false;
    closeRemoveDialog(true);
    setStatus(`Removed ${target.name}.`);
    await refresh();
  } catch (err) {
    removingInProgress = false;
    confirmRemoveBtn.disabled = false;
    cancelRemoveBtn.disabled = false;
    confirmRemoveBtn.textContent = "Remove";
    setRemoveStatus(String(err), true);
  }
});

useFaviconInput.addEventListener("change", () => {
  iconInput.disabled = useFaviconInput.checked;
  iconInput.placeholder = useFaviconInput.checked
    ? "Fetches the site's favicon on create"
    : "/path/to/icon.png or .icns";
});

editUseFaviconInput.addEventListener("change", () => {
  editIconInput.disabled = editUseFaviconInput.checked;
  editIconInput.placeholder = editUseFaviconInput.checked
    ? "Fetches the site's favicon on save"
    : "Leave blank to keep current icon";
});

form.addEventListener("submit", async (event) => {
  event.preventDefault();
  createBtn.disabled = true;
  setStatus(useFaviconInput.checked ? "Fetching favicon and creating app…" : "Creating app…");
  try {
    const iconPath = iconInput.value.trim();
    const created = await invoke("create_app", {
      name: nameInput.value.trim(),
      url: urlInput.value.trim(),
      iconPath: useFaviconInput.checked ? null : iconPath || null,
      theme: appThemeSelect.value,
      useFavicon: useFaviconInput.checked,
    });
    form.reset();
    iconInput.disabled = false;
    iconInput.placeholder = "/path/to/icon.png or .icns";
    setStatus(`Created ${created.name}.`);
    await refresh();
  } catch (err) {
    setStatus(String(err), true);
  } finally {
    createBtn.disabled = false;
  }
});

editForm.addEventListener("submit", async (event) => {
  event.preventDefault();
  if (!editingProfileId) {
    return;
  }
  saveEditBtn.disabled = true;
  cancelEditBtn.disabled = true;
  setEditStatus(editUseFaviconInput.checked ? "Fetching favicon and saving…" : "Saving changes…");
  try {
    const iconPath = editIconInput.value.trim();
    const saved = await invoke("update_app", {
      profileId: editingProfileId,
      name: editNameInput.value.trim(),
      url: editUrlInput.value.trim(),
      iconPath: editUseFaviconInput.checked ? null : iconPath || null,
      theme: editThemeSelect.value,
      useFavicon: editUseFaviconInput.checked,
    });
    closeEditDialog();
    setStatus(`Updated ${saved.name}.`);
    await refresh();
  } catch (err) {
    setEditStatus(String(err), true);
  } finally {
    saveEditBtn.disabled = false;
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

// --- Report Issue dialog (backed by Postillion) ---
const reportDialog = document.getElementById("report-issue-dialog");
const reportForm = document.getElementById("report-form");
const reportKindSelect = document.getElementById("report-kind");
const reportSubjectInput = document.getElementById("report-subject");
const reportDescriptionInput = document.getElementById("report-description");
const reportDiagnosticsEl = document.getElementById("report-diagnostics");
const reportRouteEl = document.getElementById("report-route");
const reportSubmitBtn = document.getElementById("report-submit-btn");
const reportCancelBtn = document.getElementById("report-cancel-btn");
const reportStatusEl = document.getElementById("report-status");

let reportSubmitting = false;

function setReportStatus(message, isError = false) {
  reportStatusEl.textContent = message;
  reportStatusEl.className = isError ? "status error" : "status";
}

function isReportDirty() {
  return Boolean(reportSubjectInput.value.trim() || reportDescriptionInput.value.trim());
}

function closeReportDialog(force = false) {
  if (reportSubmitting) {
    return;
  }
  if (!force && isReportDirty() && !window.confirm("Discard this report? What you entered will be lost.")) {
    return;
  }
  reportForm.reset();
  setReportStatus("");
  if (reportDialog.open) {
    reportDialog.close();
  }
}

async function openReportDialog() {
  if (reportDialog.open) {
    return;
  }
  reportForm.reset();
  setReportStatus("");
  reportDiagnosticsEl.textContent = "Loading diagnostics…";
  reportRouteEl.textContent = "Checking for the GitHub CLI…";
  reportSubmitBtn.disabled = true;
  reportDialog.showModal();
  reportSubjectInput.focus();
  try {
    const ctx = await invoke("get_issue_report_context");
    reportDiagnosticsEl.textContent = ctx.diagnostics.trim();
    reportRouteEl.textContent = ctx.gh_ready
      ? "Report files the issue with the GitHub CLI (gh)."
      : "Report opens a prefilled issue in your browser.";
    reportSubmitBtn.disabled = false;
  } catch (err) {
    reportDiagnosticsEl.textContent = "";
    reportRouteEl.textContent = "Report opens a prefilled issue in your browser.";
    setReportStatus(String(err), true);
    reportSubmitBtn.disabled = false;
  }
}

reportCancelBtn.addEventListener("click", () => closeReportDialog(false));
reportDialog.addEventListener("cancel", (event) => {
  event.preventDefault();
  closeReportDialog(false);
});

reportForm.addEventListener("submit", async (event) => {
  event.preventDefault();
  if (reportSubmitting) {
    return;
  }
  reportSubmitting = true;
  reportSubmitBtn.disabled = true;
  reportCancelBtn.disabled = true;
  reportSubmitBtn.textContent = "Reporting…";
  setReportStatus("Submitting report…");
  try {
    const res = await invoke("submit_issue_report", {
      title: reportSubjectInput.value.trim(),
      description: reportDescriptionInput.value.trim(),
      kind: reportKindSelect.value,
    });
    if (res.status === "filed" || res.status === "browser_ready") {
      reportSubmitting = false;
      closeReportDialog(true);
      setStatus(res.message);
      if (res.url) {
        await invoke("open_issue_url", { url: res.url }).catch(() => {});
      }
    } else {
      setReportStatus(res.message, true);
    }
  } catch (err) {
    setReportStatus(String(err), true);
  } finally {
    reportSubmitting = false;
    reportSubmitBtn.disabled = false;
    reportCancelBtn.disabled = false;
    reportSubmitBtn.textContent = "Report";
  }
});

if (window.__TAURI__?.event?.listen) {
  window.__TAURI__.event
    .listen("open-report-issue", () => {
      openReportDialog();
    })
    .catch((err) => {
      console.error("Failed to listen for open-report-issue event:", err);
    });
}
