---
type: assumption
summary: The first-layer rows are independent and uniform on the unit sphere, the output weights independent Rademacher signs held fixed, and the network scale is the mean-field one, inverse in the width.
axis: initialization
source: "[[young2026onestep]]"
locator: "Assumption 1"
models: ["[[Two-layer network]]"]
review: draft
---

The network is a [[Two-layer network (definition)|two-layer network]] of width $m$ with input dimension $d$, its output the fixed Rademacher readout times the activations of the first layer, times a network scale $\gamma_m$. At initialization:

- the rows $w_1, \dots, w_m$ of the first-layer weight matrix are independent and uniform on the unit sphere $\mathbb{S}^{d-1}$;
- the output weights $a_1, \dots, a_m$ are independent Rademacher variables, $\pm 1$ with equal probability, and are held fixed during the update;
- the network scale is the mean-field one, $\gamma_m \asymp m^{-1}$.

```quote
Outer weights: The coordinates of $a_{\mathrm{out}}$ are independent Rademacher variables. [...] Inner weights: The rows $w_{i}^{(0)}$ of $W_{0}$ are independent and uniform on $\mathbb{S}^{d-1}$. [...] Scaling parameter: $\gamma_{m}\asymp m^{-1/2}$ (NTK scaling) or $\gamma_{m}\asymp m^{-1}$ (mean-field scaling).
```

> [!notation]
> - $\gamma_m$ — the network scale: the factor in front of the readout, $\gamma_m \asymp m^{-1}$ for mean-field scaling and $\gamma_m \asymp m^{-1/2}$ for NTK scaling.

## Remarks

- The source states this as Assumption 1 of [[young2026onestep]], for both of its scalings; this note states the mean-field case, which its result on the maximal-update scale and its comparison with [[moniri2023theory]] use. The NTK case has $\gamma_m \asymp m^{-1/2}$ instead.
- The rows are on the unit sphere, not of radius $\sqrt{d}$ as in [[First-layer weights uniform on the sphere]]; with the mean-field scale the preactivation variance of a unit is the quadratic form of its row with the input covariance.
- The output weights are fixed during the update: only the first layer is trained.