---
type: paper
title: "Complexity of Linear Regions in Deep Networks"
authors: [Boris Hanin, David Rolnick]
year: 2019
venue: "International Conference on Machine Learning, PMLR 97:2596-2604"
arxiv: "1901.09021"
summary: Shows that at initialization with i.i.d. continuous weights the expected number of linear regions of a deep ReLU network cut by a line grows only linearly in the number of neurons, in contrast to the exponential worst-case bounds.
review: draft
---

## What it shows

> [!notation]
> - $C_{\mathrm{grad}}$ — a constant bounding the $2k$-th moment of the gradient of a pre-activation, uniformly over neurons and inputs.
> - $C_{\mathrm{bias}}$ — the supremum over neurons and over biases of the density of the bias of that neuron.
> - $C$ — a positive constant that depends only on the weight distribution and not on the architecture.

- For a fully connected ReLU network with output dimension one, the expected volume of the set where exactly $k$ neurons are on or off, inside a bounded set, is at most $\binom{\#\text{neurons}}{k} (C_{\mathrm{grad}} \cdot C_{\mathrm{bias}})^{k}$, with $C_{\mathrm{grad}}$ bounded by a constant times $\mathrm{e}^{C \sum_j 1/m_j}$, the sum running over the widths $m_j$ of the hidden layers (Corollary 4).
- With weights from a fixed symmetric distribution rescaled to variance $2/\text{fan-in}$, the bound of Corollary 4 is linear in the number of neurons.
- Empirically, on MNIST, the number of regions along a line stays within a small constant of its value at initialization during training (Section 3.1).

## Limits

The upper bounds are for the expected number of regions along a line at initialization, not the maximum over the parameters and not the number of regions in the whole input space. The distributions must have densities and be independent across layers; the bound is stated for the fully connected architecture. The experiments are on trained MNIST networks, a single dataset.