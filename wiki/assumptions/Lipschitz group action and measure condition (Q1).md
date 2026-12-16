---
type: assumption
summary: "The group acts smoothly, faithfully and properly with a Lipschitz action on the input space, and the measure satisfies the orbit-volume inverse moment condition."
axis: data
source: "[[christie2024symmetry]]"
locator: "Assumption set (Q) and Section 4.1"
review: draft
---

The locally compact Lie group $\mathcal{G}$ acts smoothly, faithfully and properly on $\mathcal{X}$, with a metric $\tau_{\mathcal{G}}$ on the group and a $\Lambda$-Lipschitz action:
$$\tau_{\mathcal{X}}(g\cdot x,g'\cdot x)\le \Lambda\,\tau_{\mathcal{G}}(g,g')$$
for all $x\in\mathcal{X}$ and $g,g'\in\mathcal{G}$. For $x\sim\mu$ and a compact neighbourhood $U$ of the identity, the source's condition (Q1) is
$$\mathbb{E}\bigl[\xi(x)^{-\kappa}\bigr]<\infty,$$
where $\kappa$ is the dimension of a principal orbit of a closed connected subgroup $G$ and $\xi(x)$ is the side length of the largest hypercube in the orthogonal projection of the local orbit of $x$ onto its tangent space at $x$.

```quote
Assumption set (Q):

(Q1)

$\mathbb{E}\big((R_{X}^{[X]_{U}})^{-d^{G}}\big)<\infty$, where $X\sim\mu$; and

[...]

Now we need to consider how a small distance $d_{\mathrm{Haus}(U)}(G,H)$ allows us to understand the behaviour of $S_{\rho}$ (for some distribution $\rho$ on $G$ with $\mathrm{supp}(\rho)\subseteq U\cap G$) over the space of $H$ invariant functions. This allows us to bound the asymptotic bias when considering $G$-invariant estimators for an $H$ invariant regression function $f$. The main requirements are bounds on derivatives of $f$ and of the action of $\mathcal{G}$. In particular, we say that $\mathcal{G}$ has a $L_{\mathcal{G}}$-Lipshitz action on $\mathcal{X}$ if $d_{\mathcal{X}}(g\cdot x,h\cdot x)\leq L_{\mathcal{G}}d_{\mathcal{G}}(g,h)$ for all $x\in\mathcal{X}$ and $g,h\in\mathcal{G}$ (with $d_{\mathcal{G}}(g,h)$ the metric on the group $\mathcal{G}$ we use to compute Hausdorff distances). Since the action of $\mathcal{G}$ is smooth this condition only means that its derivatives are bounded. An example of this is the following.
```

> [!notation]
> - $\mathcal{G}$ — the ambient locally compact Lie group of transformations.
> - $\tau$ — a distance on the input space or on the group; $\tau_{\mathcal{X}}$ is the metric on $\mathcal{X}$ and $\tau_{\mathcal{G}}$ that on $\mathcal{G}$.
> - $\Lambda$ — the Lipschitz constant of the action; the source writes it `L_{\mathcal{G}}`.
> - $g$ — an element of the group.
> - $\mu$ — the probability measure on the input space.
> - $U$ — a compact neighbourhood of the identity in the group.
> - $\xi$ — the side length of the largest cube in the tangent projection of the local orbit at an input; the source writes it `R_x^{[x]_U}`.
> - $\kappa$ — the dimension of a principal orbit of a subgroup $G$; the source writes it `d^G`.
> - $G$ — a closed connected subgroup of the ambient transformation group.

## Remarks

- The source gives condition (Q1) and its interpretation in Section 3.2: it prevents the measure from concentrating too strongly near singularities of the action. Its examples include $SO(3)$ acting on a Gaussian or uniform distribution on the unit ball.
- The source writes the orbit dimension as $d^G$; this note writes $\kappa$.
