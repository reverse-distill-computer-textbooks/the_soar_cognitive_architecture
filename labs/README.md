# Memory cues and provenance

This toy looks up the most recent lab calibration matching all cue tags. The semantic view presents a current value without a timestamp (tick 0 is a sentinel); the episodic view retains when that value was recorded. Real Soar has separate stores and richer cue matching, retrieval and encoding. Both views here deliberately share a small history to isolate the effect of exposing provenance.

Run `python3 labs/memory_cues.py` or compile with `rustc --edition=2021 -D warnings labs/memory_cues.rs -o /tmp/memory_cues` and run `/tmp/memory_cues`. Append `--test` in either case to check all two-tag masks over three records, four cues, and both modes against an independent set-membership oracle (512 comparisons). An empty cue matches any record; a cue with no matching record returns no result.
