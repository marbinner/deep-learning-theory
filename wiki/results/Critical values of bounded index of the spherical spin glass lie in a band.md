---
type: result
summary: For the spherical spin glass, every critical value whose index does not grow with the dimension lies, with probability tending to one, in the band between the ground state and the threshold energy.
rigor: proved
kind: theorem
provenance: published
source: "[[auffinger2013random]]"
locator: "Theorem 2.14, with Theorem 2.12 for the lower end of the band"
assumes: ["[[Spherical spin-glass Hamiltonian]]", "[[The number of spins grows without bound]]"]
independent-of: [data, target, architecture, initialization, algorithm]
shows: ["[[Layered structure of critical values]]"]
review: draft
---

Let $\mathcal{L}_{\Lambda,D}$ be the [[Spherical spin-glass Hamiltonian]] of order $D\ge 3$ in $\Lambda$ spins, let [[The number of spins grows without bound|the number of spins grow without bound]], and let $E_{\infty}=2\sqrt{(D-1)/D}$ be the threshold energy per spin of [[The mean number of critical points of the spherical spin glass grows at an explicit exponential rate]]. For every integer $k\ge 0$ and every $\varepsilon>0$, the probability that the Hamiltonian has a critical value of [[Index of a critical point|index]] $k$ above the level $-\Lambda(E_{\infty}-\varepsilon)$ tends to zero faster than any exponential in $\Lambda$:

$$\limsup_{\Lambda\to\infty}\frac{1}{\Lambda^{2}}\log\mathbb{P}\Bigl[\mathrm{Crit}_{\Lambda,k}\bigl((-E_{\infty}+\varepsilon,\infty)\bigr)>0\Bigr]<0 .$$

The ground state is bounded below by $-\Lambda E_0$ in the same limit, so every critical value of an index that does not grow with $\Lambda$ lies, with probability tending to one, in the band $(-\Lambda E_0,-\Lambda E_{\infty})$.

```quote
Theorem 2.14 . Let for an integer $k\geq 0$ and $\varepsilon>0$, $B_{N,k}(\varepsilon)$ be the event “there is a critical value of index $k$ of the Hamiltonian $H_{N,p}$ above the level $-N(E_{\infty}(p)-\varepsilon)$”, that is $B_{N,k}(\varepsilon)=\{\mathop{\mathrm{Crt}}\nolimits_{N,k}((-E_{\infty}(p)+\varepsilon,\infty))>0\}$. Then for all $k\geq 0$ and $\varepsilon>0$, [...] By the last theorem, all critical values of the Hamiltonian of fixed index (non diverging with $N$) must be found in the band $(-NE_{0}(p),-NE_{\infty}(p))$.
```

> [!notation]
> - $E_0$ — the ground-state energy per spin: the smallest value that the Hamiltonian takes divided by the dimension, in the limit.

## Proof

In [[auffinger2013random]], Section 5.1. The probability that a critical value of index $k$ lies above the level is bounded by the mean number of such critical values by Markov's inequality, and that mean is an expectation over the $k$-th eigenvalue of a matrix of the Gaussian orthogonal ensemble (Theorem 2.1), which is bounded by the large-deviation principle for the spectrum. The bound on the ground state is Theorem 2.12, proved in Section 5.3 from the same complexity estimates for the lower bound and from the Parisi formula for the matching upper bound, the latter only for even orders.

## Remarks

- The source writes the dimension `N` and the order `p`; this wiki writes them with the letters of [[Spherical spin-glass Hamiltonian]].
- The lower end of the band is not part of Theorem 2.14: it is the ground-state bound of Theorem 2.12, which the source combines with it in the sentence quoted last. Theorem 2.12 identifies the ground state only for even orders of at least four, and bounds it from below for every order of at least three.
- The rate in the limit is quadratic in the dimension, so the probability is smaller than any exponential; what the statement says is that such a critical value does not exist, not that it is rare among exponentially many.
- The statement is about the landscape of a random function. It names no data, target, architecture, initialization or algorithm, because the model has none of them.
