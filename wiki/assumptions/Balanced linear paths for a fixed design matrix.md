---
type: assumption
summary: "Every input coordinate has M trainable linear paths whose factors start equal on each path and can differ across paths."
axis: [architecture, initialization]
models: ["[[Deep linear network]]", "[[Diagonal linear network]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Predicting the learned function from early training]]", "[[Deep linear network]]", "[[Diagonal linear network]]"]
review: draft
---

Take a bias-free [[Deep linear network|linear network]] with $d$ input coordinates and $M\ge1$ separate paths from each coordinate to the scalar output. Every path has $L\ge2$ factors. There are $m=dM$ units in each hidden layer, no connections between paths, and a fixed normalization at the output. With $x^{(j)}$ denoting coordinate $j$,

$$f_t(x)=A(t)^\top x,\qquad
A_j(t)=\frac{1}{M}\sum_{i=1}^M\prod_{l=1}^L\theta^{(l)}_{ji}(t),\qquad 1\le j\le d.$$

All $dML$ factors are separate trainable parameters. Initialize them by

$$\theta^{(l)}_{ji}(0)=z_{ji},\qquad
z_-\le z_{ji}\le z_+,\qquad z_-=\tfrac18,\quad z_+=\tfrac38.$$

Repetitions are allowed. This is a parallel version of a [[Diagonal linear network]].

> [!notation]
> - $M$, $A_j$ — paths per input coordinate and linear predictor coefficient on that coordinate.
> - $z_{ji}$ — common initial value of the factors in path $i$ from input $j$, with $z_-$ and $z_+$ the allowed endpoints.

## Remarks

The setting extends [[Balanced parallel linear paths on three input coordinates]] by allowing any input dimension and any permitted values also in the third group. The equality along a path is imposed only at the start.
