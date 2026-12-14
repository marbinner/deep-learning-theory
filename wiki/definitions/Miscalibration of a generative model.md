---
type: definition
kind: quantity
summary: The total variation distance between a generated fact distribution and the coarsening of the fact distribution over bins of roughly equal generated mass.
source: "[[kalai2024calibrated]]"
locator: "Definition 2"
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

Let $J \ge 1$ be a number of bins. The **miscalibration** of a generated fact distribution $q$ with respect to the fact distribution $\rho$, at $J$ bins, is the total variation distance between $q$ and the coarsening of $\rho$ over the partition $\Pi_J$ of the factoids into $J$ bins of roughly equal mass under $q$, where $\rho$, $q$ and $\Pi$ are those of [[Semantic calibration of a language model]]:

$$\mathrm{Mis}_J(q,\rho) := \lVert \rho^{\Pi_J} - q \rVert_{\mathrm{TV}} .$$

It is zero exactly when $q$ is calibrated to $\rho$, and it is $1$ at most.

```quote
Let $b\in{\mathbb{N}}$ and define the adaptive partition, [...] The miscalibration of $g$ with respect to $p$ is $\mathrm{Mis}_{b}(g,p):=\left\|p^{{\mathcal{V}}_{b}(g)}-g\right\|_{\mathrm{TV}}$.
```

> [!notation]
> - $\mathrm{Mis}_J(q,\rho)$ — the miscalibration of the generated fact distribution $q$ with respect to the fact distribution $\rho$ at $J$ bins.
> - $J$ — the number of bins of the miscalibration.
> - $\mathrm{TV}$ — the total variation distance between two distributions, a number in $[0,1]$.

## Remarks

- The bins are chosen by the adaptive rule of the source, so that each has about the mass $1/J$ under $q$, and they are found from $q$ alone, so the partition depends on the model and not on the world. The source notes that other binning rules, such as bins of equal width in log-probability, give the same kind of bound, in its Appendix B.3.
- With no limit on the number of bins, the partition groups factoids by the probability $q$ gives them, and the miscalibration is zero exactly for the calibrated distributions of [[Semantic calibration of a language model]].
- The source writes the number of bins `b` and its own distributions `g` and `p`; this note writes them $J$, $q$ and $\rho$, to keep $p$ for the number of parameters.
