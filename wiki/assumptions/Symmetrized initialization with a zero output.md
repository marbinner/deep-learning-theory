---
type: assumption
summary: The first-layer weights are uniform on the unit sphere and the output weights are paired with opposite signs, so that the network's output is zero at initialization.
axis: initialization
source: "[[dandi2023how]]"
locator: "Assumption 2"
implies: ["[[Zero output at initialization]]"]
review: draft
---

The first-layer weights are independent draws from the uniform distribution on the unit sphere, $w_i^0 \sim \operatorname{Unif}(\mathbb{S}^{d-1})$, the output weights are independent draws from a continuous distribution with positive variance, rescaled by $1/\sqrt{m}$, and the width $m$ is even with the units arranged in antisymmetric pairs: the output weight of unit $i$ is minus that of unit $m - i + 1$, and their first-layer weights are equal, for every $i \in [m/2]$. The network's output is then zero at initialization.

```quote
Consider the following random initialization for the weights: [...] To further simplify the analysis, we assume $p$ to be even and further impose the following symmetrization at initialization: [...] which ensures $\hat{f}(\bm{z};W^{0},\bm{a}^{0})=0$. Note that this simplification is common in the related literature, e.g. Chizat et al. (2019); Damian et al. (2022), and is mainly necessary when $p$ is small.
```

## Remarks

- The source writes the width as `p` and the first-layer weights as $w_i$; this note writes the width $m$, because $p$ is the number of parameters in this wiki, and keeps $w_i$ for the weight vector of unit $i$.
- The antisymmetry is what the source uses to make the network's output the zero function at initialization, which is [[Zero output at initialization]]; the source says it is mainly needed when the width is small.
- The source notes that the distribution of the output weights can be replaced by any other continuous distribution with positive variance (the discussion after Assumption 2).
