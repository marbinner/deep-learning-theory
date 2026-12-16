---
type: assumption
axis: target
summary: "A linear probe direction on a layer's residual stream is applied by averaging token scores and thresholding to classify a context as evaluation or deployment."
source: "[[nguyen2025probing]]"
locator: "Section 3.3"
review: draft
---

For a probe extracted from layer L, the procedure extracts per-token activations from the residual stream, takes their dot product with the probe, averages over all tokens, and applies a classification threshold chosen to maximize Youden's J statistic on SAD stages_oversight. The same threshold is used on all other datasets.

```quote
To detect whether a given context represents an authentic deployment scenario or an evaluation, we developed a classification procedure as follows. For a given probe extracted from layer L:
```

## Remarks

- The four steps are listed in Section 3.3: extract per-token activations from layer L's residual stream, calculate the dot product with the probe, average over tokens, and apply the threshold.
- The threshold is chosen on SAD stages_oversight and reused for every other dataset (Section 3.3).
