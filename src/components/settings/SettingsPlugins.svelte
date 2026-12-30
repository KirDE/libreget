<script lang="ts">
  import { onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { t } from "$lib/i18n";
  import { getSettings, type DependencyStatus } from "./settings-helpers";
  import DependencyRow from "./DependencyRow.svelte";

  let { deps = [], installingDep = null, onInstallDep, onRefresh }: {
    deps?: DependencyStatus[];
    installingDep?: string | null;
    onInstallDep: (name: string, variant: string | null) => void;
    onRefresh?: () => void | Promise<void>;
  } = $props();

  let settings = $derived(getSettings());

  type BrowserExtStatus = {
    browser: string;
    supported: boolean;
    store_url: string | null;
    action_kind: "store" | "download" | "unavailable";
  };

  let extStatuses = $state<BrowserExtStatus[]>([]);

  onMount(async () => {
    try {
      extStatuses = await invoke<BrowserExtStatus[]>("browser_extension_status");
    } catch (e) {
      console.warn("[ext] status failed", e);
    }
  });

  function browserLabel(b: string): string {
    if (b === "firefox") return "Firefox";
    if (b === "edge") return "Microsoft Edge";
    if (b === "chrome") return "Chrome / Brave";
    if (b === "safari") return "Safari";
    return b;
  }

  function browserDescription(b: string): string {
    if (b === "firefox") return "Official Mozilla Add-ons listing. Auto-updates.";
    if (b === "edge") return "Official Edge Add-ons listing. Auto-updates.";
    if (b === "chrome") return "No Chrome Web Store listing yet. Download the latest release zip.";
    if (b === "safari") return $t("settings.browser_ext.hint_safari") as string;
    return "";
  }
</script>

{#if settings}
  <section class="section">
    <h5 class="section-title">{$t("settings.browser_ext.title")}</h5>
    <p class="muted">{$t("settings.browser_ext.description")}</p>
    <div class="card">
      {#each extStatuses as ext, i (ext.browser)}
        {#if i > 0}<div class="divider"></div>{/if}
        <div class="setting-row">
          <div class="setting-col">
            <span class="setting-label">{browserLabel(ext.browser)}</span>
            <span class="setting-path">{browserDescription(ext.browser)}</span>
          </div>
          {#if ext.store_url && ext.action_kind === "store"}
            <a class="button primary" href={ext.store_url} target="_blank" rel="noreferrer">
              {$t("settings.browser_ext.open_store")}
            </a>
          {:else if ext.store_url && ext.action_kind === "download"}
            <a class="button" href={ext.store_url} target="_blank" rel="noreferrer">
              Download latest
            </a>
          {:else}
            <span class="muted small">{$t("settings.browser_ext.unavailable")}</span>
          {/if}
        </div>
      {/each}
      <div class="divider"></div>
      <div class="setting-row">
        <div class="setting-col">
          <span class="setting-label">Official repository</span>
          <span class="setting-path">Latest releases, source code, and standalone install zips.</span>
        </div>
        <a
          class="button"
          href="https://github.com/OpenSelena/libreget-extension"
          target="_blank"
          rel="noreferrer"
        >
          GitHub
        </a>
      </div>
    </div>
  </section>

  {#if deps.length > 0}
    <section class="section">
      <h5 class="section-title">{$t('settings.dependencies.title')}</h5>
      <div class="deps-table-wrap">
        <table class="deps-table">
          <thead>
            <tr>
              <th scope="col">{$t('settings.dependencies.col_name')}</th>
              <th scope="col">{$t('settings.dependencies.col_version')}</th>
              <th scope="col">{$t('settings.dependencies.col_status')}</th>
              <th scope="col" class="deps-col-action">{$t('settings.dependencies.col_action')}</th>
            </tr>
          </thead>
          <tbody>
            {#each deps as dep (dep.name)}
              <DependencyRow
                name={dep.name}
                installed={dep.installed}
                version={dep.version}
                source={dep.source}
                path={dep.path}
                outdated={dep.outdated}
                busy={installingDep === dep.name}
                onInstall={(variant) => onInstallDep(dep.name, variant)}
                onAfterCustomFile={onRefresh}
              />
            {/each}
          </tbody>
        </table>
      </div>
    </section>
  {/if}
{/if}

<style>
  .muted { color: var(--text-dim); font-size: 12px; line-height: 1.4; margin: 0 0 8px; }
  .small { font-size: 11px; }
  .button.primary {
    background: var(--accent);
    color: var(--on-accent);
    border-color: transparent;
    font-weight: 600;
  }
</style>
