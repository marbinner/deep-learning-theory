---
type: assumption
summary: The probability that an entry is observed is at least a constant times a polynomial in the incoherence and condition-number parameters times log squared of the dimension over the dimension.
axis: regime
source: "[[ge2016matrix]]"
locator: "Theorem 5.3"
review: draft
---

The entries are [[Entries observed independently at random|observed independently with probability $\rho$]], and $\rho$ is at least

$$\rho \ge C \max\{\mu^6 \kappa^{16} r^4 ,\, \mu^4 \kappa^4 r^6\} \frac{\log^2 D}{D} ,$$

where $C$ is a large enough constant, $\mu$ and $\kappa$ are the [[Incoherent target matrix|incoherence parameter and the condition number]], and $r$ is the [[Low-rank positive semidefinite target matrix|rank of the target]]. The number of observed entries is therefore at least a constant times $D \log^2 D$, which is near-linear in the dimension.

```quote
Suppose $p\geqslant C\max\{\mu^{6}\kappa^{16}r^{4},\mu^{4}\kappa^{4}r^{6}\}d^{-1}\log^{2}d$ where $C$ is a large enough constant. Let $\alpha=32\mu\kappa r/\sqrt{d},\lambda\geqslant\mu^{2}rp/\alpha^{2}$. Then with high probability over the randomness of $\Omega$, any local minimum $X$ of $f(\cdot)$ satisfies that $f(X)=0$, and in particular, $ZZ^{\top}=XX^{\top}$.
```

> [!notation]
> - $C$ — a large enough absolute constant in the bound on the observation probability.

## Remarks

- The source writes the observation probability as `p` and the side of the matrix as `d`; this note writes $\rho$ and $D$, as [[Entries observed independently at random]] and [[Matrix completion (definition)]] do.
- The condition fixes how the number of observations grows with the dimension, not the probability itself: it holds for every $\rho$ above the bound, including a constant $\rho$ once the dimension is large enough.
- The condition is on the observations and their number, not on the target; the theorem that uses it also needs the target to be incoherent, which is [[Incoherent target matrix|a condition on the target]].
