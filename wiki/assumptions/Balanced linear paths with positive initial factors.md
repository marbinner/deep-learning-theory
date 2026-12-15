---
type: assumption
summary: "A bias-free network has separate groups of parallel paths with a positive start on each path and no uniform positive lower bound across widths."
axis: [architecture, initialization]
models: ["[[Deep linear network]]", "[[Diagonal linear network]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Predicting the learned function from early training]]", "[[Deep linear network]]", "[[Diagonal linear network]]"]
review: draft
---

Use a [[Deep linear network|linear network]] of depth $L\ge3$ with $M\ge1$ disjoint paths per input coordinate. There are $m=dM$ hidden units per hidden layer and no biases. For each coordinate $j$,

$$f_t(x)=A(t)^\top x,\qquad
A_j(t)=\frac1M\sum_{i=1}^M\prod_{l=1}^L\theta^{(l)}_{ji}(t),\qquad
\theta^{(l)}_{ji}(0)=z_{ji},\qquad 0<z_{ji}\le z_+=\tfrac38.$$

All $dML$ factors train independently. The normalization is fixed. There are no other connections.

> [!notation]
> - $M$, $A_j$ — paths per input coordinate and linear predictor coefficient on that coordinate.
> - $z_{ji}$ — common initial value of the factors in path $i$ from input $j$, with $z_-$ and $z_+$ the allowed endpoints.

## Remarks

Here $z_-=0$ is excluded. The restriction $z_{ji}\ge1/8$ gives the initialization interval of [[Balanced linear paths for a fixed design matrix]]. This parallel [[Diagonal linear network|diagonal architecture]] has separate parameters even within a path.
