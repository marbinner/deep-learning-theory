---
type: result
summary: "Spectral averaging discovers an unknown bounded-index subgroup of a known finite group and returns an exactly invariant estimator with minimax-optimal finite-dimensional risk in polynomial time."
rigor: proved
kind: theorem
provenance: published
source: "[[soleymani2026efficient]]"
locator: "Theorem 4.4"
assumes: ["[[Uniform samples on a smooth compact Riemannian manifold]]", "[[Unknown bounded-index subgroup invariant target]]", "[[Invariant Hilbert or Sobolev feature space]]", "[[Sobolev smoothness above half the dimension]]", "[[Squared loss]]", "[[Spectral averaging symmetry discovery estimator]]"]
independent-of: [initialization]
about: ["[[Learning unknown symmetries]]"]
review: draft
---

Let $G$ be a known finite reference group, and let $G_0\le G$ be an unknown subgroup with $|G_0|\ge\kappa|G|$ for some $\kappa\in(0,1]$ ([[Unknown bounded-index subgroup invariant target]]). Let $\{(x_i,y_i)\}_{i=1}^n$ be independent labelled samples from a smooth compact boundaryless $d$-dimensional Riemannian manifold $\mathcal{M}$, with inputs uniform on $\mathcal{M}$ and independent zero-mean noise variables of variance at most $\sigma^2$ ([[Uniform samples on a smooth compact Riemannian manifold]]). Let $\mathcal{H}$ be a Hilbert feature space closed under the action of $G$, unitary on $\mathcal{H}$, and let either $\mathcal{H}$ be finite-dimensional or $\mathcal{H}=\mathcal{H}^s(\mathcal{M})$ with $s>d/2$, $\alpha:=2s/d$ and the truncation of dimension $r=O(\sqrt n)$ ([[Invariant Hilbert or Sobolev feature space]], [[Sobolev smoothness above half the dimension]]). Assume the target $f^\star\in\mathcal{H}$ is $G_0$-invariant, invariant under no larger subgroup, and drawn isotropically from the $G_0$-invariant subspace. Then the spectral-averaging discovery procedure of [[Spectral averaging symmetry discovery estimator]] returns, with probability at least $1-\delta$, a generating set of size $O(\log|G_0|)$ for $G_0$ and an exactly $G_0$-invariant estimator $\hat f$ in time polynomial in $n$, $d$, $1/\kappa$, $\log|G|$ and $\log(1/\delta)$.
The estimator attains excess population risk
$$\mathcal{R}(\hat f)=O\!\left(n^{-s/(s+d/2)}\right)\quad\text{in Sobolev regression,}\qquad \mathcal{R}(\hat f)=O\!\left(\frac{\dim(\mathcal{H}^{G})}{n}\right)\quad\text{in finite dimension}.$$
In the finite-dimensional case this is the minimax-optimal rate over the class of $G_0$-invariant functions in $\mathcal{H}$; in the Sobolev case the source states the no-invariance Sobolev rate and does not claim the sharper invariant minimax rate.

```quote
#### Theorem 4.4 .

Let $G$ be a finite reference group, and consider the family of subgroups
$H\leq G$ satisfying $|H|\geq\kappa|G|$ for some $\kappa\in(0,1]$.
Let $\{(x_{i},y_{i})\}_{i=1}^{n}$ be a labeled dataset sampled from a $d$-dimensional manifold $\mathcal{M}$.
Assume the unknown $H$-invariant target function satisfies
$f^{\star}\in\mathcal{H}^{s}(\mathcal{M})$ for some $s>d/2$, and define $\alpha\coloneqq 2s/d$ (Sobolev regression), or alternatively that $\mathcal{H}$ is finite-dimensional. Moreover, $f^{\star}\in\mathcal{H}$ is drawn isotropically, according to the definition above.

Then Algorithm 3 returns, with probability at least $1-\delta$, an exactly $H$-invariant estimator $\widehat{f}$ together with a generating set for $H$, in
$\operatorname{poly}\Big(n,d,\tfrac{1}{\kappa},\log|G|,\log\tfrac{1}{\delta}\Big)$
time. The estimator achieves excess population risk
$\mathcal{R}(\widehat{f})=\mathcal{O}\!\left(n^{-s/(s+d/2)}\right)$ for Sobolev regression,
or
$\mathcal{O}(\dim(\mathcal{H}^{G})/n)$
in finite-dimensional settings. Thus, in the finite-dimensional case, it achieves the minimax optimal rate over the class of $H$-invariant functions in $\mathcal{H}$.
```

> [!notation]
> - $G$ — the known finite reference group.
> - $G_0$ — the unknown subgroup whose invariance the target has; the source writes it `H`.
> - $\kappa$ — the lower bound on $|G_0|/|G|$.
> - $\delta$ — the failure probability of the randomized estimator.
> - $\mathcal{M}$ — the smooth compact boundaryless input manifold of dimension $d$.
> - $s$ — the Sobolev smoothness order.
> - $\alpha$ — the ratio $2s/d$.
> - $r$ — the truncation dimension, $O(\sqrt n)$ in the Sobolev regime.
> - $\hat f$ — the returned exactly $G_0$-invariant estimator.
> - $\mathcal R$ — the excess population risk (population squared error), as in the source.

## Proof

The proof is Section 4.3 and Algorithm 3 of the source. A uniformly random element of the finite group $G$ lies in $G_0$ with probability at least $\kappa$, so $N=\Omega((\log|G|+\log(1/\delta))/\kappa)$ independent uniform draws contain a subset of size $O(\log|G_0|)$ lying in $G_0$ with probability at least $1-\delta$; the random Cayley graph expansion theorem of Alon and Roichman (1994) then implies that such a subset generates $G_0$ with high probability. For each candidate element $g\in G$ the procedure compares an unconstrained spectral-averaging estimator with one constrained to be $g$-invariant on a held-out test set and retains the elements whose constraint reduces test error. The retained set generates $G_0$ with high probability; fitting the spectral-averaging estimator with the constraints of the retained generating set enforces exact invariance and achieves the stated risk. In finite dimensions the risk $O(\dim(\mathcal{H}^{G})/n)$ is minimax optimal, as stated in the source; in Sobolev spaces the source states that its guarantee matches the no-invariance Sobolev rate rather than the sharper invariant minimax rate, and leaves the optimal computational–statistical trade-off open (Section 4.2).
