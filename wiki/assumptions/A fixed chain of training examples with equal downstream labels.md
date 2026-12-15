---
type: assumption
summary: "Use a fixed number of orthogonal training examples with coupling one sixth, a large first label and equal smaller labels thereafter."
axis: [data, target]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Predicting the learned function from early training]]", "[[Deep linear network]]", "[[Diagonal linear network]]"]
review: draft
---

Use [[Training examples linked by pairs of input coordinates]] with $n\ge2$ fixed independently of width and

$$\psi=\frac16,\qquad y_1=3\cdot 6^{n-1},\qquad
y_i=F=2(5/32)^L\quad(2\le i\le n).$$

> [!notation]
> - $F$ — common label after the first example.

## Remarks

This question varies the number of paths at fixed depth and fixed data. Its first label would grow exponentially if the sample size were increased.
