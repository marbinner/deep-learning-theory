---
type: assumption
axis: [architecture, initialization]
summary: For each coordinate, two neurons have equal incoming vectors and opposite outgoing weights in a bias-free two-layer network.
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Neuron alignment and condensation]]"]
review: draft
---

Use a scalar sum of $2d$ trainable neurons without biases. On each coordinate $j$ start two neurons at

$$f(x)=\sum_{j=1}^d\sum_{s\in\{-1,1\}}a_{j,s}\varphi(w_{j,s}^{\top}x),\qquad
a_{j,s}(0)=s\varepsilon,\qquad w_{j,s}(0)=\sqrt q\,\varepsilon e_j.$$

Here $\varepsilon>0$. Choose either $q=1$ and $\varphi(z)=\max(0,z)$ or $q=3$ and $\varphi(z)=z^3$. For the [[ReLU]] use derivative zero at the origin. All weights in both layers may move. The initial prediction vanishes by cancellation within each pair.

> [!notation]
> - $q$, $z$ — degree on the positive half-line and activation argument.
> - $s$, $a_{j,s}$ — initial output sign and trainable output weight.
> - $e_j$ — standard coordinate vector.
> - $\varepsilon$ — positive initial output magnitude.
