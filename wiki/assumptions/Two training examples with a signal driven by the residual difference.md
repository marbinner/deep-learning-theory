---
type: assumption
summary: "The last two input coordinates receive the same signal, twice the difference between the two training residuals."
axis: [data, target]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Predicting the learned function from early training]]", "[[Deep linear network]]", "[[Diagonal linear network]]"]
review: draft
---

At each fixed depth $L\ge3$, take exactly

$$X=\begin{pmatrix}
1&0&2&2\\
0&1&-2&-2
\end{pmatrix},\qquad
y=\begin{pmatrix}5+2F\\5-2F\end{pmatrix},
\qquad F=2(5/32)^L,\qquad x'=(0,0,1,0)^\top.$$

> [!notation]
> - $F$ — fixed offset used in the training labels.

## Remarks

The inputs have inner product $-8$. Their labels differ and do not depend on width. The coefficient vector $(5,5,F/2,F/2)^\top$ is strictly positive and interpolates. A coordinate receiving the difference of the residuals can have zero initial signal even when neither residual is zero.
