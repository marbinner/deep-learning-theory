---
type: assumption
summary: The training loss on a batch is the mean of the per-example losses, so the batch update averages the per-example gradients.
axis: objective
source: "[[liu2026glitching]]"
locator: "Appendix C.1.5"
review: draft
---

The training loss used in the batch update is the mean over the examples in the batch, not their sum: the source states that it assumes mean reduction for the loss.

```quote
Finally, we consider the update rule for $\bm{W}_{G}$ over a batch of size $B$ with learning rate $\eta$. We assume mean reduction for the loss.
```

## Remarks

- The source states this assumption in the batch aggregation step of the proof of Theorem 3.4 (Appendix C.1.5), not in the theorem statement itself.
