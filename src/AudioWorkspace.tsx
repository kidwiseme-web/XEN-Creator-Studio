import { useState, type FormEvent } from "react";

const tracks = ["narration", "music", "effects"] as const;
const labels = ["Narration", "Music", "Sound effects"];
const rate = 48000;
export type Track = typeof tracks[number];
type Level = { gain: number; mute: boolean; solo: boolean };
type Placement = {
  track: Track; at: number; start: number; end: number; gain: number;
  fadeIn: number; fadeOut: number; mute: boolean;
};
type Clip = {
  id: string; placement: Placement;
  source: { name: string; duration: number; codec: string; sampleRate: number; channels: number };
};
export type AudioView = {
  mix: { original: Level; tracks: [Level, Level, Level]; masterGain: number; clips: Clip[] };
  linked: string[]; programSamples: number; introSamples: number; active: boolean;
};
export type AudioEdit =
  | { action: "settings"; original: Level; tracks: [Level, Level, Level]; master: number }
  | { action: "edit"; id: string; placement: Placement }
  | { action: "remove" | "duplicate"; id: string }
  | { action: "split"; id: string; at: number };

const timeLabel = (samples: number) => (samples / rate).toFixed(3) + " s";

function AudioInspector({clip, linked, busy, playhead, edit, relink, waveform}: {
  clip: Clip; linked: boolean; busy: boolean; playhead: number;
  edit: (edit: AudioEdit) => void; relink: () => void;
  waveform: (id: string) => Promise<number[] | undefined>;
}) {
  const p = clip.placement;
  const [peaks, setPeaks] = useState<number[]>([]);
  const position = clip.source.duration > 0 ? p.start / clip.source.duration : 0;
  const visible = peaks.slice(Math.floor(position * peaks.length), Math.ceil(p.end / clip.source.duration * peaks.length));
  function apply(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const data = new FormData(event.currentTarget);
    const secs = (key: string) => Math.round(Number(data.get(key)) * rate);
    edit({action: "edit", id: clip.id, placement: {
      track: data.get("track") as Track, at: secs("at"), start: secs("start"), end: secs("end"),
      fadeIn: secs("fadeIn"), fadeOut: secs("fadeOut"), gain: Number(data.get("gain")), mute: data.get("mute") === "on",
    }});
  }
  return <form className="studio-audio-inspector" onSubmit={apply}>
    <h3>{clip.source.name}</h3>
    <p className="muted">{clip.source.codec} · {clip.source.sampleRate.toLocaleString()} Hz · {clip.source.channels} {clip.source.channels === 1 ? "channel" : "channels"} · {timeLabel(clip.source.duration)}</p>
    <fieldset disabled={busy}>
      <legend>Edit audio clip</legend>
      <div className="studio-audio-fields">
        <label>Track<select name="track" defaultValue={p.track}>{tracks.map((track, index) => <option key={track} value={track}>{labels[index]}</option>)}</select></label>
        {([["at", "Starts at (seconds)"], ["start", "Source in (seconds)"], ["end", "Source out (seconds)"],
          ["fadeIn", "Fade in (seconds)"], ["fadeOut", "Fade out (seconds)"]] as const).map(([key, label]) =>
          <label key={key}>{label}<input name={key} type="number" min={0} step="any" required defaultValue={p[key] / rate} /></label>)}
        <label>Clip gain (%)<input name="gain" type="number" min={0} max={100} step={1} required defaultValue={p.gain} /></label>
        <label className="studio-audio-toggle"><input name="mute" type="checkbox" defaultChecked={p.mute} /> Mute clip</label>
      </div>
      <div className="studio-actions">
        <button className="primary" type="submit">Apply audio edit</button>
        <button className="secondary" type="button" disabled={playhead <= p.at || playhead >= p.at + p.end - p.start}
          onClick={() => edit({action: "split", id: clip.id, at: playhead})}>Split audio at playhead</button>
        <button className="secondary" type="button" onClick={() => edit({action: "duplicate", id: clip.id})}>Duplicate audio clip</button>
        <button className="secondary" type="button" onClick={() => edit({action: "remove", id: clip.id})}>Remove audio clip</button>
        {linked ? <button className="secondary" type="button" onClick={() => void waveform(clip.id).then(next => {if (next) setPeaks(next);})}>Read waveform</button> :
          <button className="secondary" type="button" onClick={relink}>Locate original audio</button>}
      </div>
    </fieldset>
    {visible.length > 0 && <div className="studio-audio-wave" role="img" aria-label={"Peak waveform for " + clip.source.name}>
      {visible.map((peak, index) => <i key={index} style={{height: Math.max(1, Math.round(peak * 100)) + "%"}} />)}
    </div>}
  </form>;
}

export function AudioWorkspace({audio, busy, playhead, edit, pick, waveform}: {
  audio: AudioView; busy: boolean; playhead: number;
  edit: (edit: AudioEdit) => void;
  pick: (track: Track, at: number, relink: string | null, fit: boolean) => void;
  waveform: (id: string) => Promise<number[] | undefined>;
}) {
  const [track, setTrack] = useState<Track>("narration");
  const [fit, setFit] = useState(false);
  const [selected, setSelected] = useState<string | null>(null);
  const clip = audio.mix.clips.find(row => row.id === selected);

  const levels = [audio.mix.original, ...audio.mix.tracks];
  const selectionKey = clip ? [clip.id, ...Object.values(clip.placement)].join(":") : "";
  function updateMix(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const data = new FormData(event.currentTarget);
    const read = (index: number) => ({
      gain: Number(data.get("gain" + index)), mute: data.get("mute" + index) === "on", solo: data.get("solo" + index) === "on",
    });
    edit({action:"settings", original: read(0), tracks: [read(1), read(2), read(3)], master: Number(data.get("master"))});
  }
  return <details className="panel studio-audio" open={audio.active || undefined}>
    <summary>Audio tracks <span className="muted">· {audio.mix.clips.length} clips</span></summary>
    <div className="studio-audio-import">
      <label>Audio track<select value={track} onChange={event => setTrack(event.target.value as Track)}>
        {tracks.map((value, index) => <option key={value} value={value}>{labels[index]}</option>)}
      </select></label>
      <label className="studio-audio-toggle"><input type="checkbox" checked={fit} onChange={event => setFit(event.target.checked)} /> Trim to remaining production time</label>
      <button className="primary" disabled={busy || audio.mix.clips.length >= 12 || playhead >= audio.programSamples}
        onClick={() => pick(track, playhead, null, fit)}>Import audio at playhead</button>
    </div>
    <div className="studio-audio-lanes" aria-label="Audio timeline">
      {tracks.map((value, index) => <div className="studio-audio-lane" key={value}>
        <strong>{labels[index]}</strong>
        <div className="studio-audio-track">
          {audio.mix.clips.filter(row => row.placement.track === value).map(row => {
            const p = row.placement;
            const length = p.end - p.start;
            const linked = audio.linked.includes(row.id);
            return <button key={row.id} className="secondary studio-audio-clip" disabled={busy}
              aria-pressed={row.id === selected} title={row.source.name + " · starts " + timeLabel(p.at)}
              aria-label={row.source.name + ", " + timeLabel(p.at) + (linked ? "" : ", source missing")}
              onClick={() => setSelected(row.id)} style={{marginInlineStart: (100 * p.at / audio.programSamples) + "%", width: (100 * length / audio.programSamples) + "%"}}>
              {row.source.name}{!linked && " · Missing"}
            </button>;
          })}
        </div>
      </div>)}
    </div>
    {clip && <AudioInspector key={selectionKey} clip={clip} linked={audio.linked.includes(clip.id)} busy={busy}
      playhead={playhead} edit={edit} waveform={waveform} relink={() => pick(clip.placement.track, 0, clip.id, false)} />}
    <details className="studio-audio-mixer"><summary>Mix controls</summary>
      <form key={JSON.stringify([levels, audio.mix.masterGain])} onSubmit={updateMix}>
        <fieldset disabled={busy}><legend>Mix controls</legend>
          <div className="studio-audio-fields">
            {levels.map((level, index) => <div key={index} className="studio-audio-level">
              <label>{index === 0 ? "Original audio" : labels[index - 1]} gain (%)
                <input name={"gain" + index} type="number" min={0} max={100} required defaultValue={level.gain} /></label>
              <label className="studio-audio-toggle"><input name={"mute" + index} type="checkbox" defaultChecked={level.mute} /> Mute</label>
              <label className="studio-audio-toggle"><input name={"solo" + index} type="checkbox" defaultChecked={level.solo} /> Solo</label>
            </div>)}
            <label>Master gain (%)<input name="master" type="number" min={0} max={100} required defaultValue={audio.mix.masterGain} /></label>
          </div>
          <button className="primary" type="submit">Apply mix levels</button>
        </fieldset>
      </form>
    </details>
  </details>;
}

