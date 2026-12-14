---
type: definition
summary: Start a linear readout at zero, take one unit step for half squared loss and keep only the coordinate of largest absolute magnitude.
kind: procedure
axis: [architecture, initialization, algorithm]
assumes: ["[[Squared loss]]"]
models: ["[[Sparse parity]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Sparse parity]]"]
review: draft
---

Given a fixed ordered list of sign features $\psi_1,\ldots,\psi_M$, calculate

$$r_j=\frac1n\sum_i y_i\psi_j(x_i),\qquad
U=\min\operatorname{argmax}_{1\le j\le M}|r_j|,\qquad
g(x)=r_{U}\psi_{U}(x).$$

Equivalently, use a linear readout of the list initialized at zero. Take one gradient step of size one on half mean [[Squared loss|squared loss]] and project the readout vector in Euclidean distance onto vectors with at most one nonzero entry. Retain the first largest absolute coordinate in a tie. This rule takes no noise parameter.

> [!notation]
> - $M$, $\psi_j$ — number of unsigned candidates and candidate of index $j$.
> - $r_j$, $U$ — empirical label correlation and selected index.
> - $g$ — fitted predictor.
> - $\operatorname{argmax}$ — set of maximizing indices.

## Derivation

The gradient in readout coordinate $j$ at zero is $-r_j$. Keeping that coordinate unchanged and setting the others to zero minimizes the projection error for that support. Minimizing over supports amounts to maximizing $r_j^2$. Since every feature has empirical mean square one, $r_j$ is also the best empirical coefficient on feature $j$.
