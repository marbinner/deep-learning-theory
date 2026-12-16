---
type: result
summary: On group prefix products, extra test-time loops advance a budget-starved model's frontier into unfinished positions, but looping well past completion erodes already solved prefixes.
rigor: empirical
provenance: published
source: "[[zhang2026recurrence]]"
locator: "Section 5, Table 2"
assumes: ["[[Group prefix product task]]", "[[Outcome-only supervision]]", "[[Looped transformer (definition)]]", "[[AdamW]]", "[[Models are trained from scratch from random initializations]]"]
shows: []
architectures: ["[[Transformers]]"]
about: ["[[Looped transformers]]"]
review: draft
---

On the group prefix product task, running a trained looped transformer for more test-time loops than its training loop allowance first advances the solved prefix frontier into the unfinished late positions of budget-starved models, lifting tight-budget four-element symmetric group and operator-first five-element symmetric group models to near-complete per-token accuracy on training lengths. Pushing well past completion triggers overthinking that erodes already solved prefixes, with especially sharp collapse on the cyclic group of order 60 and tightened five-element alternating group checkpoints (Section 5, Table 2).

```quote
Running additional loops beyond the training
allowance lets the frontier advance into those unfinished positions,
lifting tight-budget $S_{4}$ and operator-first $S_{5}$ to near-complete
per-token accuracy on trained lengths. Pushing well past completion,
however, triggers overthinking that erodes already solved prefixes,
with especially sharp collapse on $\mathbb{Z}_{60}$ and tightened
$A_{5}$ checkpoints.
```

## Method

The models are the looped weight-tied transformers of the budget sweep, trained with a sequence-length curriculum and outcome-only supervision at every position, using the readout at the final loop during training (Sections 2 and 5.1; Appendix G.1, Table 12). At evaluation the training loop allowance is fixed for each checkpoint and the same trained model is decoded with its own readout after each test-time loop count `T` beyond that allowance. Per-token accuracy is averaged over supervised positions and over the first three sorted seeds (without success filtering); most of the reported trajectories at each model's training length show an initial rise followed by a fall as `T` grows, though some rows (operator-first `S5` at `n=64` and ETH prop at `n=32`) still rise over the range shown (Section 5, Table 2; Appendix F.1). The quote's tight-budget group uses logarithmic budgets with training allowance 8 at sequence length 32; the operator-first five-element model reaches 0.994 per-token accuracy at sequence length 32 and 32 test loops, while the cyclic group and transferred alternating group models collapse past `T=12` (Table 2).

## Remarks

- The effect is measured on archived checkpoints and seed subsets, so the exact peak and collapse points vary across groups and checkpoints (Section 5, Table 2; Appendix H).
- The source interprets the rescue and collapse through the same frontier picture: extra loops help until the frontier finishes, then further updates corrupt earlier answers (Section 5).
- The paper also reports on the prefix-sums benchmark that successful proportional-budget seeds extrapolate to four times the training length before collapsing on the longest official test horizon, while all logarithmic-budget seeds fail immediately beyond the training length (Section 7; Appendix B, Table 7).
