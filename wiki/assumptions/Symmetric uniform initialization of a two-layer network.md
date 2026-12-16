---
type: assumption
summary: Both layers of an even-width two-layer network start with symmetric pairs, the hidden weights uniform on the unit sphere and the output weights uniform on an interval scaled by the width.
axis: initialization
source: "[[dandi2023how]]"
locator: "Assumption 2, equations (10) and (11)"
review: draft
---

A two-layer network of even width $m$ is initialized with first-layer weights $w_i^0 \sim \operatorname{Unif}(\mathbb{S}^{d-1})$ independently and output weights $\sqrt{m}\,a_i^0 \sim \operatorname{Unif}([-1,1])$ independently, and then symmetrized in pairs:

$$a_i^0 = -a_{m-i+1}^0, \qquad w_i^0 = w_{m-i+1}^0, \qquad i = 1, \dots, m/2 .$$

The symmetry makes the output of the network zero on every input at initialization.

```quote
Consider the following random initialization for the weights:

$$\sqrt{p}\cdot a_{i}^{0}\overset{i.i.d}{\sim}\Unif([-1,1])\!\!\quad\ \ \quad\!\!\bm{w}_{i}^{0}\overset{i.i.d}{\sim}\Unif(\mathcal{S}^{d-1}).$$

(10)

The distribution of the $a_{i}$ can be replaced by any other continuous distribution with positive variance. Note that for $p=\mathcal{O}(1)$, we have $\hat{f}(\bm{z};W^{0},\bm{a}^{0})\neq 0$. To further simplify the analysis, we assume $p$ to be even and further impose the following symmetrization at initialization:

$$a_{i}^{0}=-a_{p-i+1}^{0}\quad\ \ \quad\bm{w}_{i}^{0}=\bm{w}_{p-i+1}^{0}\quad\text{for all }i\in[p/2],$$

(11)

which ensures $\hat{f}(\bm{z};W^{0},\bm{a}^{0})=0$.
```

> [!notation]
> - $a_i^0$ — the output weight of unit $i$ at initialization.

## Remarks

- The source writes the width as `p`; this note writes $m$, the wiki's symbol for the width.
- The source says the distribution of the output weights can be replaced by any continuous distribution with positive variance.
