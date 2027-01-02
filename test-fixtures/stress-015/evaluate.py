import json, sys, os, glob

ROOT = os.path.dirname(os.path.abspath(__file__))
TRUTH = json.load(open(os.path.join(ROOT, 'truth.json')))
ACTIVE = ['01_three_speakers', '02_four_speakers', '03_five_speakers', '04_six_speakers_b',
          '05_crosstalk_a', '06_crosstalk_b2', '07_rapid_interjections', '08_music_under_speech',
          '09_room_noise_c']

def overlap_len(a, b):
    return max(0.0, min(a['e'], b['end']) - max(a['s'], b['start']))

def evaluate(result_dir):
    rows = []
    total_tp = total_fp = total_fn = 0
    total_wrong_voice = 0
    for cid in ACTIVE:
        truth = TRUTH[cid]
        path = os.path.join(result_dir, cid + '.json')
        if not os.path.exists(path):
            rows.append({'clip': cid, 'error': 'missing result'})
            continue
        data = json.load(open(path, encoding='utf-8-sig'))
        if data.get('err'):
            rows.append({'clip': cid, 'error': data['err']})
            continue
        turns = [{'s': t['s'] / 1000.0, 'e': t['e'] / 1000.0, 'sp': t['sp'], 'overlap': bool(t.get('overlap')), 'uncertain': bool(t.get('uncertain'))} for t in data['turns']]
        truth_segs = truth['segments']
        truth_spk = sorted(set(s['speaker'] for s in truth_segs))
        pred_spk = sorted(set(t['sp'] for t in turns))
        # map truth speaker -> predicted speaker with largest overlap
        mapping = {}
        for sp in truth_spk:
            scores = {}
            for t in turns:
                ov = sum(overlap_len(t, s) for s in truth_segs if s['speaker'] == sp)
                scores[t['sp']] = scores.get(t['sp'], 0.0) + ov
            mapping[sp] = max(scores, key=scores.get) if scores and max(scores.values()) > 0 else None
        merged_pairs = 0
        for i in range(len(truth_spk)):
            for j in range(i + 1, len(truth_spk)):
                if mapping.get(truth_spk[i]) is not None and mapping.get(truth_spk[i]) == mapping.get(truth_spk[j]):
                    merged_pairs += 1
        # turn boundary events (start and end), tolerance 0.5 s, greedy nearest
        tol = 0.5
        tb = []
        for s in truth_segs:
            tb += [s['start'], s['end']]
        pb = []
        for t in turns:
            pb += [t['s'], t['e']]
        used = set()
        tp = 0
        for x in tb:
            best = None
            for j, y in enumerate(pb):
                if j in used:
                    continue
                d = abs(x - y)
                if d <= tol and (best is None or d < best[0]):
                    best = (d, j)
            if best is not None:
                used.add(best[1]); tp += 1
        fp = len(pb) - tp
        fn = len(tb) - tp
        total_tp += tp; total_fp += fp; total_fn += fn
        # overlap handling on truth overlap segments
        overlap_segs = [s for s in truth_segs if s.get('overlap')]
        overlap_covered = 0
        overlap_flagged = 0
        for s in overlap_segs:
            dur = max(0.001, s['end'] - s['start'])
            best_cov = 0.0
            best_turn = None
            for t in turns:
                ov = min(s['end'], t['e']) - max(s['start'], t['s'])
                if ov > best_cov:
                    best_cov = ov; best_turn = t
            if best_turn is not None and best_cov / dur >= 0.5:
                overlap_covered += 1
                if best_turn['overlap']:
                    overlap_flagged += 1
        marked_uncertain = sum(1 for t in turns if t['uncertain'])
        marked_overlap = sum(1 for t in turns if t['overlap'])
        rows.append({
            'clip': cid,
            'truth_speakers': len(truth_spk), 'pred_speakers': len(pred_spk),
            'missed': max(0, len(truth_spk) - len(pred_spk)),
            'extra': max(0, len(pred_spk) - len(truth_spk)),
            'merged_pairs': merged_pairs,
            'truth_segments': len(truth_segs), 'pred_turns': len(turns),
            'boundary_tp': tp, 'boundary_fp': fp, 'boundary_fn': fn,
            'boundary_f1': round(2 * tp / max(1, 2 * tp + fp + fn), 3),
            'overlap_segments': len(overlap_segs),
            'overlap_segments_wrongly_single_speaker': overlap_covered - overlap_flagged,
            'overlap_segments_flagged': overlap_flagged,
            'turns_marked_overlap': marked_overlap,
            'turns_marked_uncertain': marked_uncertain,
            'speaker_map': mapping,
        })
    precision = total_tp / max(1, total_tp + total_fp)
    recall = total_tp / max(1, total_tp + total_fn)
    f1 = 2 * precision * recall / max(1e-9, precision + recall)
    summary = {
        'clips': rows,
        'totals': {
            'clips': len(rows),
            'boundary_tp': total_tp, 'boundary_fp': total_fp, 'boundary_fn': total_fn,
            'boundary_precision': round(precision, 3), 'boundary_recall': round(recall, 3),
            'boundary_f1': round(f1, 3),
            'speaker_count_exact': sum(1 for r in rows if r.get('missed') == 0 and r.get('extra') == 0),
            'overlap_segments_wrongly_single_speaker': sum(r.get('overlap_segments_wrongly_single_speaker', 0) for r in rows),
            'overlap_segments_flagged': sum(r.get('overlap_segments_flagged', 0) for r in rows),
            'overlap_segments_total': sum(r.get('overlap_segments', 0) for r in rows),
        }
    }
    return summary

if __name__ == '__main__':
    result_dir = sys.argv[1] if len(sys.argv) > 1 else os.path.join(ROOT, '..', '..', '.toolchain', 'mission-057', 'baseline')
    summary = evaluate(os.path.abspath(result_dir))
    print(json.dumps(summary, indent=2))
