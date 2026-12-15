---
type: assumption
summary: "Fit two inputs in three dimensions with inner product minus three quarters and labels of opposite sign, then evaluate on the third coordinate vector."
axis: [data, target]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Predicting the learned function from early training]]", "[[Two-layer network]]"]
review: draft
---

The full training set consists of the two pairs

$$x_+=\tfrac12 e_1+e_2,\quad y_+=1,\qquad
x_-=\tfrac12 e_1-e_2,\quad y_-=-1.$$

The test input is $x'=e_3$, fixed in advance. No test label is prescribed.

> [!notation]
> - $e_i$ — standard coordinate vector in input space.

## Remarks

The training vectors have inner product $-3/4$. The first coordinate of a hidden weight affects both preactivations in the same way. The second affects them with opposite signs. The third is invisible to the training loss.
