---
type: result
summary: For a smooth nonconvex objective, any algorithm with an all-derivative oracle needs at least order Delta V_r to the one over r epsilon to the minus r plus one over r queries.
rigor: proved
kind: theorem
provenance: published
source: "[[carmon2020lower]]"
locator: "Theorem 2"
assumes: ["[[Bounded initial suboptimality of the training objective]]", "[[Lipschitz r-th derivative of the training objective]]"]
independent-of: [data, target, architecture, initialization, algorithm, regime]
uses: ["[[Epsilon-stationary point]]", "[[Oracle query complexity]]"]
quantity: ["[[Oracle query complexity]]"]
about: ["[[Lower bounds for nonconvex optimization]]"]
review: draft
---

Let $r \ge 1$ be an integer, let $\Delta > 0$ and $V_r > 0$, and consider the class of infinitely differentiable objectives with [[Bounded initial suboptimality of the training objective|initial suboptimality at most $\Delta$]] and [[Lipschitz r-th derivative of the training objective|$r$-th derivative $V_r$-Lipschitz]]. Then there is a constant $c_r > 0$, depending only on $r$, such that every algorithm whose oracle returns the value and all derivatives of the objective at the queried point has [[Oracle query complexity|worst-case query complexity]] at least

$$c_r \, \Delta \, V_r^{1/r} \, \varepsilon^{-(r+1)/r}$$

to reach an [[Epsilon-stationary point|$\varepsilon$-stationary point]]. The algorithms may be randomized and may query derivatives of every order, not only the first $r$; the lower bound is on distributional complexity, which implies the corresponding minimax lower bound.

```quote
There exist numerical constants $0<c_{0},c_{1}<\infty$
such that the following lower bound holds. Let $p\geq 1,p\in\mathbb{N}$,
and let $\Delta$, $L_{p}$, and $\epsilon$ be positive.
Then

$$\mathcal{T}_{\epsilon}\big(\mathcal{A}_{\textnormal{{rand}}},\mathcal{F}_{p}(\Delta,L_{p})\big)\geq c_{0}\cdot\Delta\left(\frac{L_{p}}{\hat{\ell}_{p}}\right)^{1/p}\epsilon^{-\frac{1+p}{p}},$$

where $\hat{\ell}_{p}\leq e^{c_{1}p\log p+c_{1}}$.
```

> [!notation]
> - $c_r$ — the constant of the lower bound, depending only on the derivative order $r$; the source's factor $\hat\ell_r^{-1/r}$ is absorbed into it.

## Proof

In the source, Theorem 2 is proved in Section 5 by constructing a distribution over smooth hard functions on a high-dimensional ball, first for zero-respecting algorithms and then extending it to all randomized algorithms with a probabilistic orthogonal-rotation argument (Sections 5.2 to 5.4).

## Remarks

- The source's function class requires infinitely differentiable functions whose $r$-th derivative is $V_r$-Lipschitz and whose initial suboptimality is at most $\Delta$; it does not require lower derivatives to be Lipschitz with prescribed constants. The hard functions of Lemma 3 do have Lipschitz derivatives of every order, with constants fixed by the construction, so objectives satisfying [[Higher-order smoothness of the training objective]] form a subclass and the bound applies to them as well.
- The exponent $(r+1)/r$ decreases with $r$: $r=1$ gives $\varepsilon^{-2}$, $r=2$ gives $\varepsilon^{-3/2}$, and as $r$ grows the exponent approaches one. The source notes that for $r=1$ gradient descent matches the rate, for $r=2$ cubic-regularized Newton's method matches it, and for general $r$ $r$-th order regularization matches it (Section 1.3).
- The lower bound holds even though the algorithms may access derivatives of all orders; it is therefore a statement about all-derivative oracle complexity and not only about first-order methods. The sharper first-order lower bounds under higher-order smoothness are in [[carmon2021lower]].
- The hard functions are constructed in a dimension that grows polynomially with the target accuracy and with the number of queries; the result does not assert the lower bound for a fixed low dimension. The source records this explicitly in Section 1.2 and in the dimension statement after the theorem.
