import { useEffect, useState } from "react";

type Appearance = "auto" | "light" | "dark";
const key = "xen.appearance";
const preference = window.matchMedia("(prefers-color-scheme: dark)");

function readAppearance(): Appearance {
  const value = localStorage.getItem(key);
  return value === "light" || value === "dark" ? value : "auto";
}

function resolve(value: Appearance) {
  return value === "auto" ? preference.matches ? "dark" : "light" : value;
}

document.documentElement.dataset.theme = resolve(readAppearance());

export function useAppearance() {
  const [appearance, setAppearance] = useState(readAppearance);
  const [systemDark, setSystemDark] = useState(preference.matches);
  const theme = appearance === "auto" ? systemDark ? "dark" : "light" : appearance;

  useEffect(() => {
    if (appearance !== "auto") return;
    const update = () => setSystemDark(preference.matches);
    preference.addEventListener("change", update);
    update();
    return () => preference.removeEventListener("change", update);
  }, [appearance]);

  useEffect(() => {
    document.documentElement.dataset.theme = theme;
  }, [theme]);

  function select(value: Appearance) {
    localStorage.setItem(key, value);
    setAppearance(value);
  }
  return { appearance, theme, select };
}

const modes = [["auto", "Auto (Windows)"], ["light", "Light"], ["dark", "Dark"]] as const;

export function AppearanceSettings({ appearance, select }: {
  appearance: Appearance;
  select: (value: Appearance) => void;
}) {
  return <fieldset className="appearance-settings">
    <legend>Appearance</legend>
    <div className="appearance-options">
      {modes.map(([value, label]) => <label key={value} className="mode">
        <input type="radio" name="appearance" checked={appearance === value}
          onChange={() => select(value)} />{label}
      </label>)}
    </div>
  </fieldset>;
}

export function LocalClock() {
  const [now, setNow] = useState(() => new Date());
  useEffect(() => {
    let timer: number | undefined;
    const update = () => {
      window.clearTimeout(timer);
      if (document.hidden) return;
      const current = new Date();
      setNow(current);
      timer = window.setTimeout(update, 60_000 - current.getTime() % 60_000 + 20);
    };
    document.addEventListener("visibilitychange", update);
    window.addEventListener("focus", update);
    update();
    return () => {
      document.removeEventListener("visibilitychange", update);
      window.removeEventListener("focus", update);
      window.clearTimeout(timer);
    };
  }, []);
  return <time className="shell-clock" dateTime={now.toISOString()}>
    {now.toLocaleString(undefined, { dateStyle: "medium", timeStyle: "short" })}
  </time>;
}
