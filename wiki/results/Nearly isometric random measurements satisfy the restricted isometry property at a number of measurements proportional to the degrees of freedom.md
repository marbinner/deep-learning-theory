---
type: result
summary: A nearly isometric random measurement operator satisfies the restricted isometry property of order r with probability close to one once the number of measurements is a constant multiple of r times the number of rows plus columns.
rigor: proved
kind: theorem
provenance: published
source: "[[recht2010guaranteed]]"
locator: "Theorem 4.2"
assumes: ["[[Nearly isometric random measurement operator]]"]
independent-of: [target, initialization, algorithm, objective, architecture, regime]
about: ["[[Matrix sensing]]"]
models: ["[[Matrix sensing]]"]
review: draft
---

Let $\mathcal{A} : \mathbb{R}^{D_1 \times D_2} \to \mathbb{R}^{k}$ be a [[Nearly isometric random measurement operator|nearly isometric random measurement operator]], with $D_1 \le D_2$. Then for every $0 < \zeta < 1$ and every integer $1 \le r \le D_1$ there are constants $c_0, c_1 > 0$, depending only on $\zeta$, such that with probability at least $1 - \exp(-c_1 k)$ the restricted isometry constant of order $r$ is at most $\zeta$ whenever

$$k \ge c_0 \, r (D_1 + D_2) \log(D_1 D_2) .$$

```quote
Fix $0<\delta<1$. If $\mathcal{A}$ is a nearly isometric random variable, then for every $1\leq r\leq m$, there exist constants $c_{0},c_{1}>0$ depending only on $\delta$ such that, with probability at least $1-\exp(-c_{1}p)$, $\delta_{r}(\mathcal{A})\leq\delta$ whenever $p\geq c_{0}r(m+n)\log(mn)$.
```

> [!notation]
> - $\zeta$ — the constant that the restricted isometry property is required to have.
> - $c_0$, $c_1$ — constants that depend only on $\zeta$.

## Proof

In the source, Section 4. The proof covers the set of matrices of rank at most $r$ by a finite net of subspaces of the Grassmannian, shows that a nearly isometric map distorts every matrix in one fixed subspace by at most $\zeta$ with probability that is exponential in the dimension of the subspace (Lemma 4.3), and shows that the distortion changes by at most a multiple of the distance between two subspaces, so that a net of subspaces suffices (Lemma 4.4).

## Remarks

- The number of measurements is a constant multiple of $r(D_1 + D_2)$, which is at most twice the number of degrees of freedom $r(D_1 + D_2 - r)$ of a rank-$r$ matrix, up to a logarithmic factor in the size of the matrix.
- The statement is not asymptotic: the constants depend only on $\zeta$, and the bound holds at every size for which the number of measurements is at least the stated quantity.
- Combined with [[Nuclear norm minimization recovers a low-rank matrix under the restricted isometry property]], it gives a guarantee for the convex estimator with random measurements: the property holds with probability at least $1 - \exp(-c_1 k)$ at the number of measurements above, and the recovery theorem then applies on that event. The source states this combination in its introduction ([[recht2010guaranteed]], Section 1).
- The source writes the numbers of rows and columns as `m` and `n` and the number of measurements as `p`; this note writes $D_1$, $D_2$ and $k$.
