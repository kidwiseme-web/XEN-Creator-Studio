import { Channel, invoke } from "@tauri-apps/api/core";
import { useEffect, useRef, useState } from "react";

export type VoiceAsset = {
  id: string;
  name: string;
  samples: number;
  sampleRate: number;
  rate: number;
};
type VoiceStatus = {
  state: "notInstalled" | "installed" | "corrupted" | "unavailable";
  engine: string;
  version: string;
  voice: string;
  assets: VoiceAsset[];
};
export type VoiceJob = "Verifying voice pack" | "Generating voice" | "Saving narration";

type Props = {
  busy: boolean;
  visible: boolean;
  canPlace: boolean;
  remainingSamples: number;
  run: (label: VoiceJob, task: (operationId: number) => Promise<void>) => Promise<void>;
  addToTimeline: (asset: VoiceAsset) => void;
  announce: (message: string) => void;
  reportPhase: (phase: string) => void;
};

const stateLabel: Record<VoiceStatus["state"], string> = {
  notInstalled: "Install the verified XEN voice pack to begin.",
  installed: "Voice pack verified. Runs locally.",
  corrupted: "The installed voice pack failed verification.",
  unavailable: "Voice Studio requires XEN’s isolated media worker.",
};
const textBytes = new TextEncoder();

export function VoiceStudio({ busy, visible, canPlace, remainingSamples, run, addToTimeline, announce, reportPhase }: Props) {
  const [local, setLocal] = useState<VoiceStatus>();
  const [script, setScript] = useState("");
  const [rate, setRate] = useState(100);
  const [current, setCurrent] = useState<VoiceAsset>();
  const [sample, setSample] = useState<VoiceAsset>();
  const player = useRef<HTMLAudioElement>(null);
  const loaded = useRef(false);
  const isInstalled = local?.state === "installed";
  const bytes = textBytes.encode(script).length;
  const playable = sample ?? current;
  const seconds = current ? current.samples / current.sampleRate : 0;
  const fits = 48000 * seconds <= remainingSamples;

  async function refresh() {
    setLocal(await invoke<VoiceStatus>("studio_voice_status"));
  }

  useEffect(() => {
    if (!visible || loaded.current) return;
    loaded.current = true;
    void refresh().catch(() => { loaded.current = false; });
  }, [visible]);

  useEffect(() => {
    if (!visible) player.current?.pause();
  }, [visible]);

  function install() {
    void run("Verifying voice pack", async operationId => {
      const installed = await invoke<boolean>("studio_voice_install", { operationId });
      if (installed) {
        await refresh();
        announce("Local voice pack installed and verified.");
      }
    });
  }

  function remove() {
    void run("Verifying voice pack", async operationId => {
      if (await invoke<boolean>("studio_voice_remove", { operationId })) {
        setSample(undefined);
        await refresh();
        announce("Local voice pack removed.");
      }
    });
  }

  function generate(preview: boolean) {
    player.current?.pause();
    void run("Generating voice", async operationId => {
      const status = new Channel<string>(reportPhase);
      const result = await invoke<VoiceAsset>("studio_voice_generate", {
        script: preview ? "" : script, rate, preview, operationId, status,
      });
      if (preview) {
        setSample(result);
        announce("Voice sample ready to play.");
      } else {
        setSample(undefined);
        setCurrent(result);
        setLocal(previous => previous && { ...previous, assets: [result, ...previous.assets].slice(0, 40) });
        announce("Narration generated.");
      }
    });
  }

  function save() {
    if (!current) return;
    void run("Saving narration", async operationId => {
      if (await invoke<boolean>("studio_voice_save", { id: current.id, operationId })) announce("Narration WAV saved.");
    });
  }

  function register() {
    if (!current) return;
    void run("Saving narration", async () => {
      await invoke<string>("studio_voice_register", { id: current.id });
      announce("Narration registered in the Media Library.");
    });
  }

  if (!local) return null;

  return <details className="panel studio-voice">
    <summary>Voice Studio</summary>
    <div className="studio-voice-body">
      <div className="studio-panel-head">
        <div>
          <strong>{local.engine}</strong>
          <p>{stateLabel[local.state]}</p>
          <p>{local.version}. Optional development pack.</p>
        </div>
        {local.state === "notInstalled" && <button type="button" className="secondary" disabled={busy} onClick={install}>Install voice pack</button>}
        {(isInstalled || local.state === "corrupted") && <button type="button" className="secondary" disabled={busy} onClick={remove}>Remove voice pack</button>}
        {local.state === "corrupted" && <button type="button" className="secondary" disabled={busy}
          onClick={() => void run("Verifying voice pack", refresh)}>Verify voice pack again</button>}
      </div>
      {isInstalled && <>
        <div className="studio-voice-settings">
          <span title={local.voice}>LJSpeech · English (US)</span>
          <label>Speaking rate <select value={rate} disabled={busy}
            onChange={event => setRate(Number(event.target.value))}>
            {[75, 85, 95, 100, 105, 115, 125].map(value => <option value={value} key={value}>{value}%</option>)}
          </select></label>
          <button type="button" className="secondary" disabled={busy} onClick={() => generate(true)}>Preview voice</button>
        </div>
        <label className="studio-voice-script">Narration script
          <textarea rows={5} value={script} onChange={event => setScript(event.target.value)} aria-describedby="studio-voice-limit" />
        </label>
        <p id="studio-voice-limit">{bytes.toLocaleString()} / 12,000 UTF-8 bytes. Generated audio and its script are kept on this device.</p>
        <button type="button" disabled={busy || !script.trim() || bytes > 12000} onClick={() => generate(false)}>Generate narration</button>
      </>}
      {local.assets.length > 0 && <label>Generated narration
        <select disabled={busy} value={current?.id ?? ""} onChange={event => {
          setSample(undefined);
          setCurrent(local.assets.find(item => item.id === event.target.value));
        }}>
          <option value="">Select a recording</option>
          {local.assets.map(item => <option value={item.id} key={item.id}>
            {item.name} · {(item.samples / item.sampleRate).toFixed(1)} seconds
          </option>)}
        </select>
      </label>}
      {playable && <audio key={playable.id} ref={player} controls preload="metadata" src={"http://xen-preview.localhost/" + playable.id}
        aria-label={sample ? "Voice sample playback" : "Generated narration playback"} />}
      {current && <div className="studio-voice-settings">
        <button type="button" className="secondary" disabled={busy} onClick={save}>Save WAV</button>
        <button type="button" className="secondary" disabled={busy} onClick={register}>Register in Media Library</button>
        <button type="button" className="secondary" disabled={busy || !canPlace || !fits}
          onClick={() => addToTimeline(current)} aria-describedby="studio-voice-placement">Add at playhead</button>
        <p id="studio-voice-placement">{!canPlace ? "Open a Studio project to place narration."
          : fits ? `${seconds.toFixed(1)} seconds on the narration track.`
          : `This ${seconds.toFixed(1)}-second narration exceeds the time available after the playhead.`}</p>
      </div>}
    </div>
  </details>;
}
