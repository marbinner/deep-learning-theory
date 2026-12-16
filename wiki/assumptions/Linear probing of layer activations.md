---
type: assumption
axis: algorithm
summary: "A linear probe direction is the normalized mean difference of token activations from testing and deployment contexts at a layer of a language model."
source: "[[nguyen2025probing]]"
locator: "Section 3.2"
review: draft
---

For each training dataset and layer, the probe direction is computed as the mean difference between token activations from testing contexts and deployment contexts, then normalized; for the SAD dataset the paper uses two distinct paradigms, a Correct-Incorrect direction computed as the difference between correct and incorrect answer-token activations and a Test-Deploy direction. The source trains 480 such probes (six training datasets across 80 layers) and selects the best-performing probe from each dataset by AUROC on SAD stages_oversight, yielding six optimised probes.

```quote
Our linear probe training methodology is similar to (Rimsky et al.,, 2024) and (MacDiarmid et al.,, 2024). For a given dataset and an N-layer model, we extracted activation vectors from each layer prior to the residual connection, resulting in N probes.
The probe direction was computed as the mean difference between token activations from testing contexts and deployment contexts, which are then normalised to ensure cross-comparison validity.
```

## Remarks

- The paper builds 480 probes from six training datasets across 80 layers and selects one best-performing probe per dataset by AUROC on SAD stages_oversight (Section 3.2).
- It baselines probes against prompt-length and special-token classifiers and against Gaussian control probes applied to the same layer (Section 3.2).
