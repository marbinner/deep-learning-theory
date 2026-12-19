---
type: assumption
summary: The weight-change penalty of the Gibbs formulation of continual learning is taken to infinity, with the norm penalty small, so that each task chooses the solution closest to the weights of the previous one.
axis: regime
source: "[[shan2024order]]"
locator: "Section 3, SI Section 8.1.1"
review: draft
---

The tasks are learned under [[Sequential training with a weight-change penalty]], in the infinite-width limit of the network, and the penalty on the change of the weights is taken to infinity while the norm penalty on the weights is taken small — the source writes the two penalties with its own symbols `\lambda` and `\sigma` (Section 3). In this limit the hidden-layer weights of the source's full theory still change over time, but the source finds this change empirically weak and, for simplicity, assumes the weights to stay at their initialization (SI Section 8.1.1); under this approximation, learning a task amounts to fitting its readout on a fixed feature layer. The condition restricts only the regime: the widths, the penalties and the data are otherwise free.

```quote
Our theory of single-head CL, exact in the infinite-width limit of $N\rightarrow\infty,\alpha\rightarrow 0$, allows analytical evaluations of $\langle\mathcal{L}(f_{t},D)\rangle$ for arbitrarily long task sequences (SI Eqs. 27, 28). [...] We also focus our discussion here to the case where forgetting is minimized by taking $\lambda\rightarrow\infty$ and $\sigma\ll 1$ (SI 8.8.1.1).
```

## Remarks

- The limit is the source's own setting for its simplified single-head theory (Section 3): the source calls the version that keeps the hidden-layer weights fixed at their initialization "naively simplified" and reports that it reproduces the key qualitative behaviors of the full theory (Figure 8); the finite-$\lambda$ statements of the source hold for finite $\lambda$ (Section 4.4).
- The paper's SI cross-references number these sections "SI 8.8.1" and "SI 8.8.1.1", but the rendered SI headings are 8.1 and 8.1.1; the headings are used here and in the locators.
- In the Gibbs reading of the source (Figure 1b), the limit is the one in which each task chooses, among its own solutions, the one closest to the weights sampled while learning the previous task.
- This is a condition on the penalty of [[Sequential training with a weight-change penalty]], not on the fit: the model still interpolates each task's data, and what the limit fixes is how far the weights move between tasks.