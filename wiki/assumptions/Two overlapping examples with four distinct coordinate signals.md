---
type: assumption
summary: "Two nonorthogonal examples with unequal labels supply four pairwise nonproportional columns and leave the third coefficient undetermined."
axis: [data, target]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Predicting the learned function from early training]]", "[[Deep linear network]]", "[[Diagonal linear network]]"]
review: draft
---

Use exactly

$$X=\begin{pmatrix}1&0&1&1/2\\0&1&1&3/2\end{pmatrix},
\qquad y=(2,3)^\top,\qquad x'=(0,0,1,0)^\top.$$

## Remarks

The probe selects the third coefficient. Both rows measure this coefficient, and no two columns are proportional. The vector $(5/4,7/4,1/2,1/2)^\top$ interpolates.
