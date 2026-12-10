---
type: result
summary: For an incoherent positive semidefinite target whose entries are observed independently at random, every local minimum of the regularized factorized objective recovers the target exactly.
rigor: proved
kind: theorem
provenance: published
source: "[[ge2016matrix]]"
locator: "Theorem 5.3"
assumes: ["[[Matrix completion (definition)]]", "[[Incoherent target matrix]]", "[[Entries observed independently at random]]", "[[Observation probability at least a polynomial multiple of log squared over the dimension]]"]
independent-of: [initialization, algorithm]
excludes: ["[[Spurious local minimum]]"]
models: ["[[Matrix factorization]]"]
review: draft
---

Let $Z^\star$ be an [[Incoherent target matrix|incoherent]] positive semidefinite target of rank at most $r$ of side $D$, and let each entry be [[Entries observed independently at random|observed independently with probability $\rho$]]. Let $f$ be the objective of [[Matrix completion (definition)]] with

$$\alpha = \frac{32 \mu \kappa r}{\sqrt{D}} , \qquad \lambda \ge \frac{\mu^2 r \rho}{\alpha^2} ,$$

and suppose that

$$\rho \ge C \max\{\mu^6 \kappa^{16} r^4 ,\, \mu^4 \kappa^4 r^6\} \frac{\log^2 D}{D}$$

for a large enough constant $C$. Then, with high probability over the set $\mathcal{I}$ of observed entries, every local minimum $U$ of $f$ satisfies $f(U) = 0$, and in particular

$$U U^\top = Z^\star .$$

```quote
Suppose $p\geqslant C\max\{\mu^{6}\kappa^{16}r^{4},\mu^{4}\kappa^{4}r^{6}\}d^{-1}\log^{2}d$ where $C$ is a large enough constant. Let $\alpha=32\mu\kappa r/\sqrt{d},\lambda\geqslant\mu^{2}rp/\alpha^{2}$. Then with high probability over the randomness of $\Omega$, any local minimum $X$ of $f(\cdot)$ satisfies that $f(X)=0$, and in particular, $ZZ^{\top}=XX^{\top}$.
```

> [!notation]
> - $C$ — a large enough absolute constant in the bound on the observation probability.

## Proof

In the source, Section 5. The proof shows that a point satisfying the first- and second-order necessary conditions for a local minimum must lie in the incoherent region where the penalty vanishes, and that inside that region the second-order condition forces the error $U U^\top - Z^\star$ to vanish.

## Remarks

- The theorem is about the objective and not about an algorithm. The source draws the algorithmic conclusion separately, from a general result on perturbed gradient methods: stochastic gradient descent from an arbitrary starting point, and gradient descent from a random one, reach the target in polynomial time (Theorem 1.2).
- The penalty on the rows of the factor is part of the theorem, not an optional addition: without it the analysis cannot exclude local minima whose factor has a very long row.
- The statement holds with high probability over the random set of observed entries; the target itself is fixed.
- The source writes the observation probability as `p` and the side of the matrix as `d`; this note writes $\rho$ and $D$, and it writes the penalty `R` as $\Psi$ because $R$ is the wiki's symbol for the risk.
