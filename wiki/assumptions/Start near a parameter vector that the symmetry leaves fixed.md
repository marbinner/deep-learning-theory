---
type: assumption
summary: Training starts at a parameter vector that the symmetry of the loss leaves fixed, such as zero, plus a perturbation in any direction whose size goes to zero.
axis: initialization
provenance: original
author: "Claude Opus 5.6"
date: "2026-12-22"
about: ["[[Symmetries of the loss landscape]]", "[[Specialization of attention heads]]"]
review: draft
---

The [[Loss invariant under a group of orthogonal maps of the parameters|loss is invariant under a group of orthogonal maps]] with the symmetric set $\mathcal{I}$. Training starts at

$$\theta_0=\bar\theta_0+\varepsilon\xi,\qquad \bar\theta_0\in\mathcal{I},\quad\lVert\xi\rVert\le1,\quad\varepsilon>0 .$$

The point $\bar\theta_0$ is fixed, the direction $\xi$ is arbitrary, and statements are about small $\varepsilon$.

> [!notation]
> - $\bar\theta_0$ — the point of the symmetric set near which training starts.
> - $\varepsilon$ — the size of the perturbation at the start.
> - $\xi$ — the direction of the perturbation at the start.

## Remarks

- **Small random weights** are the case $\bar\theta_0=0$, which is always in $\mathcal{I}$. For independent Gaussian weights $\varepsilon$ is their standard deviation times the length of a standard Gaussian vector, which is close to $\sqrt p$ if $p$ is large.
- **The perturbation need not be symmetric.** For a random $\xi$ most of it lies across $\mathcal{I}$ if this set has a small dimension.
