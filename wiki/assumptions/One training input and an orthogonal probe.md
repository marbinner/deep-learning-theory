---
type: assumption
summary: "The learner sees only the first coordinate vector with label two. Its prediction on the second coordinate vector is the quantity to compare."
axis: [data, target]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Two-layer network]]", "[[Neural tangent kernel]]", "[[Predicting the learned function from early training]]"]
review: draft
---

In dimension two the entire sample is the pair $(e_1,2)$ with $e_1=(1,0)$. Evaluate the trained function at $e_2=(0,1)$.

> [!notation]
> - $e_j$ — standard basis vector along coordinate $j$.

## Remarks

No label at the probe is specified. A difference in the predictions measures disagreement between functions. It does not rank them by test error.
