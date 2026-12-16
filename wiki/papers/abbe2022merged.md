---
type: paper
title: "The merged-staircase property: a necessary and nearly sufficient condition for SGD learning of sparse functions on two-layer neural networks"
authors: [Emmanuel Abbe, Enric Boix-Adsera, Theodor Misiakiewicz]
year: 2022
venue: "Proceedings of the 35th Conference on Learning Theory (COLT 2022), PMLR 178:4782-4887"
arxiv: "2202.08658"
summary: "Characterizes the sparse Boolean targets that a two-layer network trained by batch SGD in the mean-field regime learns from a sample size linear in the ambient dimension: the merged-staircase property is necessary and nearly sufficient."
review: draft
---

## What it shows

Let $d$ be the ambient dimension, $P$ the number of relevant Boolean coordinates of the target, and $N$ the width of the network.

- Defines strong $O(d)$-SGD-learnability: for every accuracy, there exist hyperparameters within stated regularity conditions A0--A3 and an initialization for which a two-layer network trained by batch SGD with fresh samples, width up to $\mathrm{e}^d$, reaches test error $\varepsilon$ from $O(d)$ samples with probability at least $9/10$, uniformly over the location of the $P$ relevant coordinates; the hyperparameters and the initialization may depend on the target and the accuracy (Definition 4).

> [!notation]
> - $P$ — the number of relevant coordinates of the target. Here $P$ counts coordinates, not parameters.
> - $N$ — the width of the network.
> - $\varepsilon$ — the accuracy the statement reaches.
> - $z_j$ — the $j$-th relevant Boolean coordinate of the target, $j = 1, \dots, P$.

- Proves a dimension-free limit: for a target that depends on $P$ of $d$ Boolean coordinates, the mean-field dynamics of the network concentrates, as $d \to \infty$, on a dynamics in the $P$ relevant coordinates with an effective Gaussian smoothing, with an explicit non-asymptotic error bound (Theorem 5), and strong learnability is equivalent to that limit dynamics reaching zero risk (Theorem 6).
- Proves necessity: if the Fourier support of the target is not a merged staircase — the monomials cannot be ordered so that each adds at most one new variable — the limit dynamics of the mean-field regime with first-layer weights initialized at zero stays bounded away from zero risk (Theorem 7).
- Proves near-sufficiency: every merged-staircase target is strongly $O(d)$-SGD-learnable almost surely over its Fourier coefficients, for a high-degree polynomial activation (Theorem 9), and vanilla staircases $z_1 + z_1 z_2 + \dots + z_1 \cdots z_P$ are learnable for any activation with non-vanishing derivatives up to order $P$ at zero (Theorem 10).

- Proves a separation from linear methods: any linear method on any feature map needs $\min(n, q) = d^{\omega(1)}$ samples for vanilla staircases of growing degree (Proposition 12), while the network needs $d^{O(1)}$.

> [!notation]
> - $q$ — the dimension of the feature space of the linear method. Here $q$ is a feature-space dimension, not a count of neurons.
> - $\omega(1)$ — a function that grows without bound; the standard little-omega of complexity theory.

## Limits

- The characterization is for one setting: two-layer networks, batch SGD in the mean-field regime, sparse Boolean targets with a fixed or slowly growing number of relevant coordinates, and $O(d)$ sample complexity. The paper itself says the condition "hinges on the particular setting" and conjectures different scaling for $l$-leap staircases and a role for depth (Section 6).
- The paper's own examples show symmetric merged-staircase targets whose dynamics is degenerate and not learnable, so sufficiency holds only up to a measure-zero set.
- The activation in the near-sufficiency theorem is a high-degree polynomial $(1+x)^L$ with $L = 2^{8P}$, truncated outside $(-1,1)$.
