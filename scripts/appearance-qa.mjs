import assert from "node:assert/strict";
import { join } from "node:path";
import { writeFile } from "node:fs/promises";

export async function appearanceQa(ctx) {
  const {root, evaluate, waitFor, current, launch, replace} = ctx;
  const go = async name => {
    await waitFor("Boolean(document.querySelector('[data-workspace=Settings]'))");
    await evaluate("document.querySelector('[data-workspace=" + name + "]').click()");
  };
  const selected = name => "Array.from(document.querySelectorAll('input[name=appearance]')).find(input => input.parentElement.textContent.trim() === " + JSON.stringify(name) + ")";
  const appearance = name => evaluate(selected(name) + ".click()");
  const theme = value => waitFor("document.documentElement.dataset.theme === '" + value + "'");
  const state = () => evaluate(`({
    theme: document.documentElement.dataset.theme,
    background: getComputedStyle(document.documentElement).backgroundColor,
    foreground: getComputedStyle(document.documentElement).color,
    panel: getComputedStyle(document.querySelector('.shell-info')).backgroundColor,
    systemDark: matchMedia('(prefers-color-scheme: dark)').matches,
    clock: document.querySelector('.shell-clock').textContent,
    timezone: Intl.DateTimeFormat().resolvedOptions().timeZone,
    title: document.title,
  })`);
  await go("Settings");
  assert.equal(await evaluate(selected("Auto (Windows)") + ".checked"), true);
  const system = await state();
  assert.equal(system.theme, system.systemDark ? "dark" : "light");
  assert.equal(system.title, "XEN Creator Studio");
  await appearance("Light");
  await theme("light");
  const light = await state();
  await current().screenshot(join(root, "light-settings.png"));
  await go("Home");
  await current().screenshot(join(root, "light-home.png"));
  await go("Download");
  await current().screenshot(join(root, "light-download.png"));
  await go("Studio");
  await current().screenshot(join(root, "light-studio.png"));
  await go("Help");
  await current().screenshot(join(root, "light-help.png"));
  await go("Settings");
  await appearance("Dark");
  await theme("dark");
  const dark = await state();
  assert.notEqual(light.background, dark.background);
  assert.notEqual(light.panel, dark.panel);
  await current().screenshot(join(root, "dark-settings.png"));
  await go("Studio");
  await current().screenshot(join(root, "dark-studio.png"));

  await current().close(true);
  replace(await launch());
  await go("Settings");
  await theme("dark");
  assert.equal(await evaluate(selected("Dark") + ".checked"), true);
  await appearance("Auto (Windows)");
  await current().mediaFeatures([{name:"prefers-color-scheme", value:"light"}]);
  await theme("light");
  await current().mediaFeatures([{name:"prefers-color-scheme", value:"dark"}]);
  await theme("dark");
  await current().viewport(580, 640);
  await current().mediaFeatures([
    {name:"forced-colors", value:"active"},
    {name:"prefers-reduced-motion", value:"reduce"},
  ]);
  assert.equal(await evaluate("matchMedia('(forced-colors: active)').matches"), true);
  assert.equal(await evaluate("document.documentElement.scrollWidth <= innerWidth"), true);
  await current().screenshot(join(root, "forced-colors-580.png"));
  await current().viewport();
  await current().mediaFeatures([]);
  await writeFile(join(root, "appearance-results.json"), JSON.stringify({system, light, dark, restart: "dark", auto: ["light","dark"], forcedColors: true, reducedMotion: true}, null, 2));
  console.log("Appearance verified on exact package: explicit Light and Dark, persisted restart, emulated OS changes and 580px forced-colors layout.");
}
