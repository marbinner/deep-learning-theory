---
type: result
summary: On the group prefix product task over S4, endpoint frontier speed grows nearly proportionally to nominal demand d=1/m across measurable scale-s models spanning an eightfold range of proportional training loop budgets.
rigor: empirical
provenance: published
source: "[[zhang2026recurrence]]"
locator: "Section 5.1 and Section 6"
assumes: ["[[Group prefix product task]]", "[[Outcome-only supervision]]", "[[Looped transformer (definition)]]", "[[AdamW]]", "[[Models are trained from scratch from random initializations]]"]
shows: []
architectures: ["[[Transformers]]"]
about: ["[[Looped transformers]]"]
review: draft
---

On the group prefix product task over the symmetric group on four elements, across measurable `scale-s` models spanning an eightfold range of proportional training loop budgets, the endpoint speed at which the solved prefix frontier advances grows nearly proportionally to the nominal training demand `d = 1/m` (the reciprocal of the specified loops per position; sequence length divided by training loop budget is the realized demand and can differ by integer rounding), closely tracking the identity line. The relation holds for models that form a measurable frontier inside the observation window; extremely loose schedules fail to form one. Matched-weight continuation from identical checkpoints shows that tightening the loop budget accelerates the frontier and solves the tighter native budget, while relaxing it slows the frontier or prevents one from forming (Section 5.1, Figure 4; Section 6, Table 3).

```quote
Across measurable scale-s $S_{4}$ models spanning an eightfold
range of proportional budgets, endpoint frontier speed grows nearly
proportionally with nominal demand $d=1/m$, tracking the identity line
closely (Figure 4, left, with per-demand medians and
fit details in Appendix Table 14). This relation is
conditional on forming a measurable frontier inside the observation
window: extremely loose schedules ($T=3n$) fail to produce a
measurable frontier, whereas looser proportional budgets ($T=2n$)
reliably do.
```

## Method

The model is a looped transformer with shared weights, input injection through a learned linear adapter, pre-norm blocks and no positional encoding except in controls; training uses a length curriculum up to sequence length 32 with AdamW, learning rate $3\times 10^{-4}$, weight decay 0.01, gradient clipping at 1.0 and batch size 256 (Appendix G.1, Table 12). The loop budget is set proportional to sequence length, `T = ceil(m n)` for multipliers `m` spanning `0.25` to `3`, with the nominal demand written `d = 1/m` (Appendix G.1, Table 12). At evaluation every intermediate loop is decoded with the model's own readout; the target at each position is the cumulative group product, and the frontier speed is the endpoint rate at which the solved prefix stops growing in the archived evaluation windows (Sections 2 and 4; Appendices A.1 and F). Matched-weight continuation forks stay and switch copies from identical source checkpoints on shared data streams with fresh AdamW state and equal optimizer updates, with tightening and relaxation directions over complete eight-seed pairs (Section 6, Table 3).

## Remarks

- The clean proportional law is measured on the four-element symmetric group; the source reports that the five-element alternating group, parity and cyclic group do not establish the same power law, so budget selection is empirical for each task algebra and recipe (Section 5.1).
- The result is measured from archived model populations with limited seeds and particular threshold and window conventions; the source lists these as limitations (Appendices F and H).
- The frontier is an observable quantity defined by decoding intermediate predictions with the shared readout; it need not equal the model's internal algorithm (Sections 2 and 4).
