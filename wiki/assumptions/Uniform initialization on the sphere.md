---
type: assumption
summary: The initial parameter of spherical online SGD is drawn uniformly from the unit sphere, with no conditioning on its correlation with the truth.
axis: initialization
source: "[[young2026when]]"
locator: "Section 3"
models: ["[[Single-index models]]"]
review: draft
---

The initial parameter $w_0$ of [[Spherical online SGD|spherical online SGD]] is drawn uniformly from the unit sphere $\mathbb{S}^{d-1}$, with no conditioning on its correlation with the target direction. Its correlation with the target is then of order $d^{-1/2}$, the scale of a uniform draw on the sphere: with probability $1 - 2d^{-A}$ for every fixed $A > 0$, the correlation is at most $\sqrt{2A \log d / d}$ in absolute value.

```quote
Labels are realizable, $y=\sigma(w^{*\top}x)$ for $w^{*}\in\mathbb{S}^{d-1}$. We run online projected SGD [...] from uniform $w_{0}$. With $a=(w^{*}-\rho w)/\sqrt{1-\rho^{2}}$ and $\xi=a^{\top}x$, spherical gradient flow obeys $\dot{\rho}=-\sqrt{1-\rho^{2}}\,\mathcal{S}(w,w^{*})$ for the signal
```

> [!notation]
> - $w_0$ — the initial parameter of the run, a unit vector drawn from the sphere.
> - $A$ — the exponent of the probability the correlation bound holds with: any fixed power of the dimension.

## Remarks

- This is the initialization of the source's single-neuron results: the uniform draw on the full sphere, with no conditioning on the upper half-sphere that [[Uniform initialization on the upper half-sphere]] states for [[benarous2021online]]. For a realizable single-index target with a strictly increasing link the two directions are distinguishable, so no symmetry conditioning is needed.
- A uniform draw on the sphere is spread with high probability: its largest coordinate is of order $\sqrt{\log d / d}$, which is what makes [[Spherical online SGD stays incoherent under product input laws]] apply from the start.
- The source uses the uniform draw also in the failure construction of [[A sparse target with a bump-concentrated activation expels spherical online SGD]]: from a uniform start, SGD with that activation barely moves, since the initial drift is proportional to the first Hermite coefficient.