---
type: assumption
summary: The potential of the reference Gibbs density is smooth, confining in the radial direction, and has a Lipschitz gradient.
axis: objective
source: "[[hu2021mean]]"
locator: "Section 2, Assumption 2.2"
review: draft
---

The reference density of the entropy is proportional to $\mathrm{e}^{-U}$ on $\mathbb{R}^D$, where $U:\mathbb{R}^D\to\mathbb{R}$ is smooth, satisfies

$$\nabla U(\theta)\cdot\theta\ge c\lVert\theta\rVert^2+c'$$

for all $\theta\in\mathbb{R}^D$ and some constants $c>0$ and $c'\in\mathbb{R}$, and has a Lipschitz continuous gradient. In particular $U$ grows at least quadratically at infinity and its Laplacian is bounded.

> [!notation]
> - $U$ — the potential of the reference Gibbs density.
> - $D$ — the dimension of the parameter space of one particle.
> - $c, c'$ — the positive and additive constants of the radial confinement inequality.

```quote
The function $U:\mathbb{R}^{d}\rightarrow\mathbb{R}$ belongs to $C^{\infty}$.
Further,

- i)

there exist constants $C_{U}>0$ and $C_{U}^{\prime}\in\mathbb{R}$ such that

$\displaystyle\nabla U(x)\cdot x\geq C_{U}|x|^{2}+C_{U}^{\prime}\quad\mbox{for all}\penalty\ \penalty\ x\in\mathbb{R}^{d}\,.$

(2.2)

- ii)

$\nabla U$ is Lipschitz continuous.
```

## Remarks

- The standard choice is $U(\theta)=\frac12\lVert\theta\rVert^2$, the standard Gaussian reference density; the source says so after the assumption. The relative entropy with respect to a Gaussian makes its sublevel sets compact, which gives existence of a minimizer of the free energy.
- The source writes the parameter as `x` and its dimension as `d`; here the parameter is $\theta$ and the dimension is $D$, to reserve $x$ and $d$ for an input and its dimension. The constants are written `C_U` and `C_U^{'}` in the source and $c$ and $c'$ here.
- The free energy for this reference is the one of [[Free energy of a measure-valued objective]] with reference density proportional to $\mathrm{e}^{-U}$ and `\tau=\sigma^2/2` in the source's notation. Chizat and Nitanda use the Lebesgue reference, which corresponds to $U\equiv0$ and no confinement from the entropy; there the weight-decay penalty plays that role.
