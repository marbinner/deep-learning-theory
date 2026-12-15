---
type: assumption
summary: "Each input coordinate feeds a separate group of parallel depth-L paths whose factors start positive and equal within each path."
axis: [architecture, initialization]
models: ["[[Deep linear network]]", "[[Diagonal linear network]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Predicting the learned function from early training]]", "[[Deep linear network]]", "[[Diagonal linear network]]"]
review: draft
---

Take a bias-free [[Deep linear network|linear network]] of depth $L\ge2$ with three inputs and $M\ge1$ disjoint paths per input. All layers use the same path ordering, with $m=3M$ hidden units per hidden layer. The scalar predictor is

$$f_t(x)=\sum_{j=1}^3 A_j(t)x^{(j)},\qquad
A_j(t)=\frac1M\sum_{i=1}^M\prod_{l=1}^L \theta^{(l)}_{ji}(t).$$

Here $x^{(j)}$ denotes coordinate $j$. All $3ML$ path weights are distinct trainable parameters. The factor $1/M$ is fixed. There are no other connections. Initially

$$\theta^{(l)}_{ji}(0)=z_{ji},\qquad
z_-\le z_{ji}\le z_+,\qquad
z_-=\tfrac18,\quad z_+=\tfrac38,\qquad z_{3i}=z_-.$$

The first two groups allow arbitrary repetitions. The factors along a path start equal. They are free to move independently.

> [!notation]
> - $M$, $A_j$ — paths per input coordinate and linear predictor coefficient on that coordinate.
> - $z_{ji}$ — common initial value of the factors in path $i$ from input $j$, with $z_-$ and $z_+$ the allowed endpoints.

## Remarks

This is a parallel version of a [[Diagonal linear network]]. Varying $M$ changes the number of independently trained products for a coefficient. The input dimension stays three.
