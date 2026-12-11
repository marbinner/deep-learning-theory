---
type: paper
title: "Phase diagram for two-layer ReLU neural networks at infinite-width limit"
authors: ["Tao Luo", "Zhi-Qin John Xu", "Zheng Ma", "Yaoyu Zhang"]
year: 2021
venue: "Journal of Machine Learning Research 22"
arxiv: "2007.07497"
doi:
summary: A phase diagram of the training regimes of two-layer ReLU networks at infinite width, separated by how far the input weights move from initialization, with condensation as the signature of the strongly nonlinear regime.
review: draft
---

## What it shows

- Draws a **phase diagram** for two-layer ReLU networks in the infinite-width limit, with two coordinates that fix the initialization and the output scale, and separates three dynamical regimes by the relative change of the input weights $\mathrm{RD}(\theta_w)=\lVert\theta_w(t)-\theta_w(0)\rVert/\lVert\theta_w(0)\rVert$ as $m\to\infty$ (Section 4.1).
- The **linear regime** has $\sup_t \mathrm{RD}\to 0$: the network stays near its linearization, as in a kernel or random-feature model. The **critical regime** has $\sup_t\mathrm{RD}\to O(1)$ and the [[Mean-field limit]] is one point in it. The **condensed regime** has $\sup_t\mathrm{RD}\gg 1$: the input weights move far from initialization and the active neurons condense at a few discrete orientations (Sections 4.1, 4.2).
- **Theorem 6** (linear regime, proved): under the source's Assumption 1 (the Gram matrices are strictly positive definite) and Assumption 2 (the scaling limits $\gamma,\gamma'$ exist), for $\gamma<1$ or $\gamma'>\gamma-1$, with high probability over the initialization, $\lim_{m\to\infty}\sup_t\mathrm{RD}(\theta_w(t))=0$ (Theorem 1, the informal statement of Theorem 6).
- **Theorem 8** (condensed regime, proved): under the source's Assumption 2 and Assumption 3 (the labels satisfy $\max_i y_i\ge 1/2$ and the network is trained to empirical risk at most $1/(32n)$), for $\gamma>1$ and $\gamma'<\gamma-1$, for sufficiently large $m$ with high probability over the initialization, $\sup_t\mathrm{RD}(\theta_w(t))\gg 1$; the condensation itself is demonstrated experimentally, not proved (Sections 4.2, 5).

> [!notation]
> - $\mathrm{RD}$ — the relative change of the input weights: $\mathrm{RD}(\theta_w(t)) = \lVert\theta_w(t)-\theta_w(0)\rVert / \lVert\theta_w(0)\rVert$.
> - $\gamma$ — the first coordinate of the phase diagram, which compares the scale of the input weights to the width; $\gamma'$ is the second, comparing the output weights to the input weights.

## Limits

- The phase diagram is in the infinite-width limit, which the paper takes as its starting point because the regimes cannot be sharply identified at finite width; the experiments compare widths $m=10^3,10^4,10^6$ (Sections 4.1, 4.2).
- The condensed regime is characterized by experiments; its mechanism and its implicit regularization are left open (Sections 4.2, 6).
- It is for two-layer ReLU networks with mean squared loss and gradient flow; other activations and depths are not covered here.