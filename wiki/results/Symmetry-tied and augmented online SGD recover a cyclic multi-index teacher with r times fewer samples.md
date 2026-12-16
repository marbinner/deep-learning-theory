---
type: result
summary: "For polynomial links of information exponent at least three, weight tying and full-group augmentation save a factor r in the samples spherical online SGD needs to weakly recover a cyclic multi-index teacher."
rigor: proved
kind: theorem
provenance: published
source: "[[waber2026symmetry]]"
locator: "Theorem 3.2"
assumes: ["[[Isotropic Gaussian covariates]]", "[[Cyclic multi-index teacher with a polynomial link]]", "[[Symmetry-tied and symmetry-agnostic two-layer students]]", "[[Random teacher direction and spherical initialization]]", "[[Correlation loss]]", "[[Step sizes of the three online spherical SGD procedures]]", "[[High-dimensional cyclic teacher regime]]"]
uses: ["[[Spherical online SGD]]", "[[Information exponent (definition)]]"]
models: ["[[Multi-index models]]"]
about: ["[[Learning unknown symmetries]]"]
review: draft
---

Let $d\ge 1$, let $r$ divide $d$, and let $\Pi$ be the cyclic shift of coordinates by $d/r$, so the teacher orbit is $\{\Pi^k w^\star\colon 0\le k<r\}$. Assume standard Gaussian inputs, a random teacher direction $w^\star$ and independent uniform initial weights, and a polynomial link $g$ with information exponent $p_1\ge 3$ ([[Cyclic multi-index teacher with a polynomial link]]). Fix $\rho\in(0,1)$ independently of $d$, and fix $A>A_\ast(p_1,P)$ where $A_\ast$ is the threshold of the source. Set $\eta_d=d^{-p_1/2}(\log d)^{-A}$, and run the three single-pass spherical SGD procedures of [[Symmetry-tied and symmetry-agnostic two-layer students]] with step sizes $\eta_d^{\mathsf T}=\eta_d$, $\eta_d^{\mathsf U}=\sqrt{s/r}\,\eta_d$ and $\eta_d^{\mathsf A}=\sqrt{rs}\,\eta_d$ ([[Step sizes of the three online spherical SGD procedures]]). Let $M_g(u)=\max_{v\in\Gamma_g(w^\star)}\langle v,u\rangle$, where $\Gamma_g(w^\star)$ is the teacher orbit, additionally including $-v$ when $g$ is even, and let
$$\mathcal{R}_n^{\mathsf k}(\rho)=\left\{\max_{0\le t\le n}\max_{1\le j\le s_{\mathsf k}} M_g(w_t^{j,\mathsf k})\ge\rho\right\}.$$
Then, as $d\to\infty$ with $r=d^\delta$, $0<\delta<1/2$ and $s\le d^\kappa$, the sample complexities $n_{\mathsf k}(\rho)$ for weak recovery $\mathbb{P}(\mathcal{R}_n^{\mathsf k}(\rho))\to1$ satisfy, up to logarithmic factors,
$n_{\mathsf T}(\rho)$ and $n_{\mathsf A}(\rho)$ of order $d^{p_1-1}$, and $n_{\mathsf U}(\rho)$ of order $r\,d^{p_1-1}$.
Thus weight tying and full-group augmentation save the factor $r$ in sample complexity, while the symmetry-agnostic untied procedure pays for every direction in the orbit.

```quote
#### Theorem 3.2 (Sample complexity of weak recovery, $p\geq 3$) .

Suppose that Assumptions 1(i), 2, and 3 hold. Fix $\rho\in(0,1)$, independently of $d$. Then there exists $A_{\ast}=A_{\ast}(p,P)>0$ such that, for every fixed $A>A_{\ast}$, the following holds. Set

$$\eta_{d}=d^{-p/2}(\log d)^{-A},$$

and run the three online spherical SGD procedures (5) with step sizes

$$\eta_{d}^{\mathsf{T}}=\eta_{d},\qquad\eta_{d}^{\mathsf{U}}=\sqrt{\frac{s}{r}}\,\eta_{d},\qquad\eta_{d}^{\mathsf{A}}=\sqrt{rs}\,\eta_{d}.$$

(6)

Then the sample complexities for weak recovery at level $\rho$ satisfy

$$n_{\mathsf{T}}(\rho),\;n_{\mathsf{A}}(\rho)=\widetilde{\Theta}\!\left(\frac{d^{(p-2)/2}}{\eta_{d}}\right)=\widetilde{\Theta}(d^{p-1}),\qquad n_{\mathsf{U}}(\rho)=\widetilde{\Theta}\!\left(\frac{r\,d^{(p-2)/2}}{\eta_{d}}\right)=\widetilde{\Theta}(rd^{p-1}).$$

Thus, up to logarithmic factors, weight tying and exact data augmentation achieve weak recovery at the same $d^{p-1}$ scale as vanilla Gaussian single-index online SGD (Ben Arous et al., 2021; Damian et al., 2023), while the unaugmented untied procedure requires an additional factor $r$. The upper bounds in Theorem 3.2 are stronger than Definition 3.1 requires: any fixed weight of the untied or augmented procedure achieves weak recovery at the corresponding sample scale, so the proof does not rely on selecting the best among $s$ initializations. Conversely, the lower bounds hold uniformly over all $s$ weights. The proof combines the upper bounds of Theorem 5.1 with the lower bounds of Theorem 5.4; see Subsection 5.5.
```

> [!notation]
> - $r$ — the number of directions in the cyclic teacher orbit; here $r=d^\delta$.
> - $\delta$ — the exponent of the number of directions in the dimension, $0<\delta<1/2$.
> - $\kappa$ — the exponent bounding the number of student weights $s$.
> - $s$ — the number of weights of an untied or augmented student; $s_{\mathsf T}=1$ and $s_{\mathsf U}=s_{\mathsf A}=s$.
> - $\Pi$ — the cyclic-shift permutation matrix.
> - $w^\star$ — the teacher direction.
> - $g$ — the polynomial link; the source writes it `\sigma`.
> - $p_1$ — the information exponent of the link; the source writes it `p`.
> - $P$ — the highest Hermite degree of the link.
> - $A$ — the logarithmic exponent in the step size.
> - $A_\ast$ — the link-dependent threshold on $A$.
> - $\rho$ — the fixed weak-recovery level in $(0,1)$.
> - $u$ — a unit vector tested for correlation with the teacher orbit.
> - $v$ — an element of the identifiable teacher orbit.
> - $M$ — the maximum correlation of a unit vector with an element of the identifiable teacher orbit; $M_g(u)$ is its value at $u$.
> - $\Gamma_g(w^\star)$ — the identifiable teacher orbit, up to cyclic shift and global sign when $g$ is even.
> - $\mathcal{R}_n^{\mathsf k}(\rho)$ — the weak-recovery event of procedure $\mathsf k$ within $n$ samples.
> - $\mathsf{T}$, $\mathsf{U}$, $\mathsf{A}$ — labels of the tied, untied and augmented procedures.
> - $\mathsf{k}$ — a label of one of the three procedures.
> - $q$ — the correlation of a unit weight with an orbit direction; $q_k(w)$ is the correlation with the $k$-th orbit direction.
> - $\psi$ — the population drift potential $\psi(z)=\sum_{\ell=p_1}^{P}a_\ell^2 z^\ell$.
> - $z$ — the scalar argument of the population drift potential.

## Proof

The proof is the source's Section 5.1 and the proofs of Theorem 3.2 in Section 5.5, combining the upper bound of Theorem 5.1 with the non-escape lower bound of Theorem 5.4. For the upper bound, the population drift of the tied student is
$$-\sum_{k=0}^{r-1}\psi(q_k(w)),\qquad q_k(w)=\langle\Pi^k w^\star,w\rangle,\qquad \psi(z)=\sum_{\ell=p_1}^{P}a_\ell^2 z^\ell,$$
with $\psi'(q)=p_1a_{p_1}^2 q^{p_1-1}+O(|q|^{p_1})$ near zero. Random initialization gives a unique largest relevant correlation of order $\sqrt{\log r/d}$, separated from its competitors by a gap; during a microscopic phase the gap widens until the leader reaches an intermediate scale, and during the macroscopic phase the population drift drives it to $\rho$ while competitors stay small. Under correlation loss the untied population objective is additive across weights, so each weight obeys the same reduction with drift smaller by a factor $r$ and fluctuations smaller only by $\sqrt r$; at the prescribed step sizes this multiplies the sample complexity by $r$. Augmentation averages each stochastic gradient over the orbit and leaves the population objective unchanged, so its one-weight dynamics matches the tied one up to lower-order terms. The lower bound is the non-escape event of Theorem 5.4, which keeps every weight at microscopic correlation until the stated scale, uniformly over all $s$ weights.
