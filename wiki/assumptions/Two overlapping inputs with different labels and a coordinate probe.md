---
type: assumption
summary: "Fit two nonorthogonal examples whose labels differ and predict on a coordinate that neither example separates from the next."
axis: [data, target]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Predicting the learned function from early training]]", "[[Deep linear network]]", "[[Diagonal linear network]]"]
review: draft
---

Use exactly the two training pairs

$$x_1=(1,1,0)^\top,\quad y_1=2,\qquad
x_2=(1,1,1)^\top,\quad y_2=3.$$

Fix the unseen probe $x'=(1,0,0)^\top$ before training.

## Remarks

The two inputs have inner product two. Interpolation by a linear function fixes the sum of its first two coefficients and the value of its third. It leaves the probe prediction undetermined.
