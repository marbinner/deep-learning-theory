---
type: result
summary: For gradient flow on the factorized matrix sensing objective, the rank of the factor never exceeds its rank at initialization.
rigor: proved
kind: lemma
provenance: published
source: "[[eftekhari2020limitations]]"
locator: "Lemma C.1"
assumes: ["[[Matrix factorization regression]]", "[[Gradient flow (definition)]]"]
independent-of: [data, target, initialization, regime]
shows: []
quantity: []
uses: ["[[Matrix factorization regression]]"]
models: ["[[Matrix sensing]]"]
about: ["[[Initialization and rank selection]]"]
review: draft
---

Consider [[Matrix factorization regression|matrix factorization regression]] with symmetric measurement matrices $A_1, \dots, A_k$ and [[Gradient flow (definition)|gradient flow]] on the squared-error objective $\lVert \mathcal{A}(UU^\top) - v \rVert^2$, starting from an initialization $U_0 \in \mathbb{R}^{D \times r}$. Then for every $t \ge 0$,

$$\operatorname{rank}(U(t)) \le \operatorname{rank}(U_0).$$

> [!notation]
> - $U(t)$ — the factor at time $t$ under gradient flow.

```quote
#### Lemma C.1 (Rank of gradient flow) .

For an initialization $U_{0}\in\mathbb{R}^{d\times p}$, the (flow) satisfies

$\displaystyle\mathrm{rank}(U(t))\leq\mathrm{rank}(U_{0}),\qquad t\geq 0.$

(23)

Proof sketch of Lemma C.1.
The claim in Lemma C.1 follows from writing the analytic singular value decomposition (SVD) of $U(t)U(t)^{\top}$, then taking its derivative with respect to time $t$, and finally observing that any zero singular value of $U(t)U(t)^{\top}$ remains zero throughout time. The detailed proof is deferred to the appendix. $\blacksquare$
```

## Proof

In [[eftekhari2020limitations]], Appendix C states Lemma C.1 and Appendix D proves it: the product $U(t)U(t)^\top$ has an analytic singular value decomposition, and its singular values evolve so that any zero singular value remains zero for all time.

## Remarks

- The source writes the side length as `d`, the number of columns of the factor as `p`, and the objective with the scaling $1/8$; this note uses $D$ and $r$. The scaling only changes the speed of time and not the trajectory.
- The inequality means that gradient flow cannot increase the rank of the factor; it does not say that the rank decreases, nor which rank below the initialization rank the limit has.
- It implies that any limit point of gradient flow has rank at most $\operatorname{rank}(U_0)$, so two initializations of different ranks can in principle only reach interpolants whose ranks are bounded by their respective initialization ranks.
