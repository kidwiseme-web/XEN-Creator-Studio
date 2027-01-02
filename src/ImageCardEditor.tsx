import { useEffect, useState, type FormEvent } from "react";

export type Slot = "intro" | "outro";
export type DisplayMode = "fit" | "fill" | "center";
export type CardSettings = { durationMs: number; mode: DisplayMode };
export type Card = CardSettings & { name: string; imageUrl: string | null };
export type Composition = { url: string; segments: { name: string; startUs: number; endUs: number }[] };

export function ImageCardEditor({ slot, card, disabled, pick, apply, remove }: {
  slot: Slot; card: Card | null; disabled: boolean;
  pick: (relink: boolean) => void; apply: (settings: CardSettings) => void; remove: () => void;
}) {
  const [seconds, setSeconds] = useState("");
  const [mode, setMode] = useState<DisplayMode>("fit");
  const name = slot === "intro" ? "Intro" : "Outro";
  const durationMs = card?.durationMs;
  const savedMode = card?.mode;

  useEffect(() => {
    setSeconds(durationMs === undefined ? "" : String(durationMs / 1000));
    setMode(savedMode ?? "fit");
  }, [durationMs, savedMode]);

  function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    apply({ durationMs: Math.round(Number(seconds) * 1000), mode });
  }

  return <section className="panel image-card" aria-labelledby={slot + "-heading"}>
    <div className="studio-panel-head">
      <h3 id={slot + "-heading"}>{name}</h3>
      {card && <button className="secondary" disabled={disabled} onClick={remove}>Remove {slot}</button>}
    </div>
    {card ? <>
      {card.imageUrl && <img src={card.imageUrl} alt={name + " image preview"} />}
      <p className="muted">{card.name}</p>
      <button className="secondary" disabled={disabled} onClick={() => pick(!card.imageUrl)}>
        {card.imageUrl ? "Replace " + slot + " image" : "Relink " + slot + " image"}
      </button>
      <form className="card-fields" onSubmit={submit}>
        <label htmlFor={slot + "-duration"}>{name} duration in seconds</label>
        <input id={slot + "-duration"} type="number" min="0.1" max="30" step="0.001" required
          value={seconds} disabled={disabled} onChange={event => setSeconds(event.target.value)} />
        <label htmlFor={slot + "-mode"}>{name} display mode</label>
        <select id={slot + "-mode"} value={mode} disabled={disabled} onChange={event => setMode(event.target.value as DisplayMode)}>
          <option value="fit">Fit</option><option value="fill">Fill</option><option value="center">Center</option>
        </select>
        <button className="secondary" type="submit" disabled={disabled}>Apply {slot} settings</button>
      </form>
    </> : <button className="secondary" disabled={disabled} onClick={() => pick(false)}>Add {slot} image</button>}
  </section>;
}
