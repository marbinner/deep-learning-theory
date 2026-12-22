---
type: assumption
summary: "Each weight vector starts at an independent uniform point of a sphere whose radius is a fixed, large negative power of the input dimension."
axis: initialization
source: "[[ren2025emergence]]"
locator: "Theorem 2.1 and Section 2.1"
review: draft
---

The weight vectors start as independent uniform draws from the sphere of radius $d^{-C}$ in $\mathbb{R}^d$, for a large constant $C > 0$.

```quote
We initialize the student neurons ${\bm{v}}_{k}\sim\mathrm{Unif}(\mathbb{S}^{d-1}(\sigma_{0}))$, where $\sigma_{0}=1/\poly(d)$ is a parameter we specify in the sequel.
```

> [!notation]
> - $C$ — a large constant that depends on the activation only.

## Remarks

- The output of the network is negligible at the start, and stays so until a unit has found a direction. The directions of the vectors are uniform on the sphere, so each has an overlap of order $1/\sqrt d$ with a given direction of the target.
- [[Gaussian weight vectors of about unit length]] is the contrasting start, at which the output is of order one.
