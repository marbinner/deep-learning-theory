---
type: result
summary: The covering number of the Euclidean ball of radius r in dimension d at radius epsilon is at most one plus twice r over epsilon to the d, an exponential bound in the dimension.
rigor: proved
kind: theorem
provenance: published
source: "[[zhang2026empirical]]"
locator: "Theorem 4.4"
uses: ["[[Covering number of a set]]"]
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
quantity: ["[[Covering number of a set]]"]
about: ["[[Covering numbers and metric entropy]]"]
review: draft
---

Let $\mathcal{B}_2^d(r)$ be the closed Euclidean ball of radius $r \ge 0$ in $\mathbb{R}^d$. For every $\varepsilon > 0$, its [[Covering number of a set|covering number]] in the Euclidean distance satisfies

$$N(\varepsilon, \mathcal{B}_2^d(r), \lVert \cdot \rVert) \le \left( 1 + \frac{2r}{\varepsilon} \right)^d .$$

```quote
Theorem 4.4 . The covering numbers of $\ell_2$ ball of radius $R$ on $\mathbb{R}^{\iota}$ satisfy for any $\epsilon>0$: $$N(\epsilon,\mathcal{B}_{2}^{\iota}(R),\|\cdot\|_{2})\leq\left(1+\frac{2R}{\epsilon}\right)^{\iota}\,.$$
```

> [!notation]
> - $\mathcal{B}_2^d(r)$ — the closed Euclidean ball of radius $r$ in $\mathbb{R}^d$.
> - $r$ — the radius of the ball.

## Proof

In the source, Theorem 4.4 is formalized as the Lean theorem `coveringNumber_euclideanBall_le`, and the paper gives no proof sketch; Appendix A lists the statement with the textbook result it follows. The bound is stated in Section 4 as part of the least-squares application.

## Remarks

- The source writes `ι` for the dimension and `‖·‖₂` for the Euclidean norm; this note writes $d$ and $\lVert \cdot \rVert$, as the wiki's notation does.
- The bound is an upper bound only. The source does not state a lower bound, and the note therefore does not claim one.
- At radius one and $\varepsilon = 0.1$ the bound is $21^d$: about $441$ in two dimensions, about $1.7 \times 10^{13}$ in ten, and about $1.7 \times 10^{132}$ in one hundred. The exponent is the dimension, not the number of points of a sample.
- The result is a statement about a geometric set and names no distribution, model or algorithm.
