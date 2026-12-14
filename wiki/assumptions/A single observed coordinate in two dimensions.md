---
type: assumption
summary: "The entire regression sample consists of one input on the first coordinate axis with target one. The second coordinate never appears in the training signal."
axis: [data, target]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Optimizer-dependent implicit bias]]", "[[Step size and solution selection]]"]
review: draft
---

The sole training input is $(1,0)$ with label one. The comparison input is $(0,1)$. No label at that input is used for training.

## Remarks

Many linear maps fit the sample. The second input tests whether the learning rule chooses the same map away from the observed axis.
