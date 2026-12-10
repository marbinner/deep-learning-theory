---
type: assumption
summary: The fine-tuning trajectory converges to a local minimum of its training loss.
axis: trajectory
source: "[[kumar2022fine]]"
locator: "Proposition 3.6"
review: draft
---

The [[Fine-tuning (definition)|fine-tuning]] trajectory converges to a local minimum of its training loss.

```quote
and that fine-tuning converges to a local minimum of its loss, then fine-tuning does better ID almost surely
```

## Remarks

- This is a condition on the run, not on the setup: it is not guaranteed by the data, the model or the optimizer, and the source assumes it for the in-distribution comparison.
- The condition is only needed for [[Fine-tuning has lower in-distribution error than linear probing when the pretrained features are imperfect]]; the out-of-distribution results of the source do not assume it.