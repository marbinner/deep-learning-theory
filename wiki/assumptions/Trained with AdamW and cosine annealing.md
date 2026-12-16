---
type: assumption
summary: "The pairwise-retrieval experiment trains every configuration with AdamW, learning rate 10 to the minus 3, weight decay 10 to the minus 2, cosine annealing and 16 seeds."
axis: algorithm
source: "[[yu2026infoflow]]"
locator: "Appendix C.4, Training"
implies: ["[[AdamW]]"]
review: draft
---

Every configuration of the pairwise retrieval experiment of [[yu2026infoflow]] is trained for 16 independent runs with different random seeds using [[AdamW]] with learning rate $10^{-3}$, weight decay $10^{-2}$, and a cosine annealing learning-rate schedule.

```quote
Each configuration is trained for $16$ independent runs with different
random seeds.
We use the AdamW optimizer with learning rate $10^{-3}$ and weight
decay $10^{-2}$,
with a cosine annealing schedule.
```

## Remarks

- The source does not report the batch size, the number of training steps or the stopping rule, so this condition fixes only the optimizer, the learning rate, the decay, the schedule family and the number of seeds.
- The condition is one condition on the algorithm because one run meets both the AdamW optimizer condition and the cosine schedule.
