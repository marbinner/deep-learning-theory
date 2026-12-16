---
type: result
summary: "For the pure quadratic Hermite link, online spherical SGD recovers the cyclic teacher subspace with d samples under weight tying and full-group augmentation, and with r times as many under untied training."
rigor: proved
kind: theorem
provenance: published
source: "[[waber2026symmetry]]"
locator: "Theorem 3.7"
assumes: ["[[Isotropic Gaussian covariates]]", "[[Cyclic multi-index teacher with the pure quadratic link]]", "[[Symmetry-tied and symmetry-agnostic two-layer students]]", "[[Random teacher direction and spherical initialization]]", "[[Correlation loss]]", "[[Step sizes of the three online spherical SGD procedures]]", "[[High-dimensional cyclic teacher regime]]"]
uses: ["[[Spherical online SGD]]"]
models: ["[[Multi-index models]]"]
about: ["[[Learning unknown symmetries]]"]
review: draft
---

Keep the setting and notation of [[Symmetry-tied and augmented online SGD recover a cyclic multi-index teacher with r times fewer samples]], but take the pure quadratic link $g(z)=h_2(z)=(z^2-1)/\sqrt2$ ([[Cyclic multi-index teacher with the pure quadratic link]]). Let $\mathcal{S}^\star=\operatorname{span}\{\Pi^k w^\star\colon 0\le k<r\}$ be the teacher subspace, and for a unit weight $w$ let $w^\parallel$ be its orthogonal projection onto $\mathcal{S}^\star$. Fix $\rho\in(0,1)$ independently of $d$, fix $A>A_0$ for the universal threshold $A_0$ of the source, and set $\eta_d=d^{-1}(\log d)^{-A}$ with the same relative step-size scalings $\eta_d^{\mathsf T}=\eta_d$, $\eta_d^{\mathsf U}=\sqrt{s/r}\,\eta_d$ and $\eta_d^{\mathsf A}=\sqrt{rs}\,\eta_d$ as in the polynomial theorem. Then the sample complexities $n_{\mathsf k}^{(2)}(\rho)$ for weak subspace recovery,
$$\mathbb{P}\left(\max_{0\le t\le n}\max_{1\le j\le s_{\mathsf k}}\bigl\lVert (w_t^{j,\mathsf k})^\parallel\bigr\rVert^2\ge\rho\right)\to1\qquad (d\to\infty),$$
satisfy
$$n_{\mathsf T}^{(2)}(\rho),\;n_{\mathsf A}^{(2)}(\rho)=\widetilde{\Theta}(d),\qquad n_{\mathsf U}^{(2)}(\rho)=\widetilde{\Theta}(r\,d).$$
Thus the quadratic case has the same factor-$r$ separation between symmetry-aware and symmetry-agnostic learning as the polynomial case with $p_1\ge3$, now for recovery of the teacher subspace rather than a single direction.

```quote
#### Theorem 3.7 (Sample complexity of weak subspace recovery) .

Suppose Assumption 1(ii), 2, and 3 hold. Fix $\rho\in(0,1)$, independently of $d$. Then there exists a universal constant $A_{0}>0$ such that, for every fixed $A>A_{0}$, the following holds. Set

$$\eta_{d}=d^{-1}(\log d)^{-A},$$

(8)

and use the same relative learning-rate scaling across the three procedures as in (6). Then the sample complexities for weak subspace recovery at level $\rho$ satisfy

$\displaystyle n_{\mathsf{T}}^{(2)}(\rho),\;n_{\mathsf{A}}^{(2)}(\rho)=\widetilde{\Theta}\!\left(\frac{1}{\eta_{d}}\right)=\widetilde{\Theta}(d),\qquad n_{\mathsf{U}}^{(2)}(\rho)=\widetilde{\Theta}\!\left(\frac{r}{\eta_{d}}\right)=\widetilde{\Theta}(rd).$

Thus, the pure quadratic case exhibits the same $r$-fold separation between symmetry-aware and symmetry-agnostic learning as for $p\geq 3$: weight tying and data augmentation achieve weak subspace recovery at scale $\widetilde{\Theta}(d)$, whereas the untied procedure requires $\widetilde{\Theta}(rd)$ samples. The proof is provided in Subsection 5.5, combining the upper bounds of Theorem 5.3 with the lower bounds of Theorem 5.4.
```

> [!notation]
> - $z$ — the scalar argument of the link.
> - $r$ — the number of directions in the cyclic teacher orbit; here $r=d^\delta$.
> - $\delta$ — the exponent of the number of directions in the dimension, $0<\delta<1/2$.
> - $\kappa$ — the exponent bounding the number of student weights $s$.
> - $s$ — the number of weights of an untied or augmented student.
> - $\Pi$ — the cyclic-shift permutation matrix.
> - $w^\star$ — the teacher direction.
> - $g$ — the link function $h_2$.
> - $h_2$ — the normalized quadratic Hermite polynomial.
> - $A$ — the logarithmic exponent in the step size.
> - $A_0$ — the universal threshold on $A$ in Theorem 3.7.
> - $\rho$ — the fixed weak-subspace-recovery level in $(0,1)$.
> - $\mathcal{S}^\star$ — the subspace spanned by the teacher orbit.
> - $\operatorname{span}$ — the linear span of the listed vectors.
> - $\mathsf{T}$, $\mathsf{U}$, $\mathsf{A}$ — labels of the tied, untied and augmented procedures.
> - $\mathsf{k}$ — a label of one of the three procedures.

## Proof

The proof is the source's Section 5.1 and the proof of Theorem 3.7 in Section 5.5, using the upper bound of Theorem 5.3 and the lower bound of Theorem 5.4. For the quadratic link the squared norm in the teacher subspace is, up to a $1+o(1)$ factor, the sum of squared correlations,
$$\lVert w^\parallel\rVert^2=(1+o(1))\sum_{k=0}^{r-1}q_k(w)^2,$$
whose initial value is of order $r/d$ and whose population drift makes it grow multiplicatively. Controlling the accumulated stochastic and normalization errors shows that the tied and augmented procedures reach a fixed level $\rho$ within $O(\eta_d^{-1}\log(d/r))$ samples, while the untied procedure requires $r$ times as many. The lower bound is the same non-escape event of Theorem 5.4 with $p_1=2$, which keeps $\lVert w^\parallel\rVert^2=o(1)$ before the stated scale for every weight.
