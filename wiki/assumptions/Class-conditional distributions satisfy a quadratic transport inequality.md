---
type: assumption
summary: Each class-conditional distribution satisfies a Talagrand quadratic transport-cost inequality with a class-dependent concentration scale.
axis: data
source: "[[dohmatob2019generalized]]"
locator: "Definition 1, Section 2.2; Theorem 2, Section 2.3"
review: draft
---

For each class $k$ the conditional distribution $P_k$ of the input given the label $k$ has support $\mathcal{X}_k$ that is a finite-dimensional smooth Riemannian manifold, and $P_k$ has finite second moment, written $P_k\in\mathcal{P}^2(\mathcal{X})$. There is a scale $\kappa_k>0$ such that $P_k$ satisfies the quadratic transport inequality: for every probability measure $\nu$ on $\mathcal{X}$ absolutely continuous with respect to $P_k$,

$$W_2(\nu,P_k)\le\sqrt{2\kappa_k^2\operatorname{KL}(\nu \,\Vert\, P_k)},$$

where $W_2$ is the 2-Wasserstein distance and $\operatorname{KL}$ is the relative entropy.

> [!notation]
> - $P_k$ — the conditional distribution of the input given the label $k$.
> - $\mathcal{P}^2(\mathcal{X})$ — the Wasserstein space of probability measures on $\mathcal{X}$ with finite second moment.
> - $\kappa_k$ — the concentration scale of the class-conditional distribution of class $k$ in the quadratic transport inequality.
> - $\nu$ — a probability measure absolutely continuous with respect to $P_k$.
> - $W_2$ — the 2-Wasserstein distance between probability measures.

```quote
We will assume that all the $\mathcal{X}_{k}$’s are
finite-dimensional smooth Riemannian manifolds.

[...]

Fix a reference measure $\mu$ in $\mathcal{P}^{2}(\mathcal{X})$, the
Wasserstein space of all probability measures $\mu$ on the metric space
$\mathcal{X}$ with finite order moment, i.e such that there exists a point $a\in\mathcal{X}$ with $\mathbb{E}_{X\sim\mu}[d_{\mathcal{X}}(a,X)^{2}]<\infty$.

[...]

#### Definition 1 ($\text{T}_{2}(c$) property –a.k.a Talagrand $W_{2}$
transportation-cost inequality) .

$\mu$ is said to satisfy $\text{T}_{2}(c)$ if
for every other distribution $\nu$ on $\mathcal{X}$, which is absolutely
continuous w.r.t $\mu$ (written $\nu\ll\mu$), one has

$\displaystyle W_{2}(\nu,\mu)\leq\sqrt{2c\kl(\nu\|\mu)},$

[...]

Suppose that for some $\sigma_{k}>0$, $P_{X|k}$ has the $\text{T}_{2}(\sigma_{k}^{2})$ property on the conditional
manifold $\mathcal{X}_{k}:=\supp(P_{X|k})\subseteq\mathcal{X}$.
```

## Remarks

- The source writes the concentration scale squared as the parameter `c` of its `T_2(c)` property and applies it to the class-conditional distribution with `c = sigma_k^2`. The inequality is the quadratic transportation-cost inequality of Talagrand, also called the $W_2$ transport-entropy inequality.
- The property is monotone in the scale: a larger scale makes the inequality weaker. By Marton's blowup lemma it implies the concentration inequality that the source uses to bound robust accuracy ([[dohmatob2019generalized]], Definitions 1 and 2, Lemma 1).
- The condition is on the class-conditionals, not on the joint distribution or on a classifier; the source lists log-concave densities on manifolds with a curvature lower bound, elliptical Gaussians and uniform measures on compact manifolds of positive Ricci curvature as examples (Section 2.5).
