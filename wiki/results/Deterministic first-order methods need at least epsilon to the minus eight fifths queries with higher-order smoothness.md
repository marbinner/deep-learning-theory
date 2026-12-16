---
type: result
summary: Deterministic first-order methods on a smooth nonconvex objective with Lipschitz derivatives up to order r at least three need at least order Delta epsilon to the minus eight fifths queries, even when r is arbitrarily large.
rigor: proved
kind: theorem
provenance: published
source: "[[carmon2021lower]]"
locator: "Theorem 2, the case p>=3"
assumes: ["[[Deterministic first-order algorithm]]", "[[Bounded initial suboptimality of the training objective]]", "[[Higher-order smoothness of the training objective]]"]
independent-of: [data, target, architecture, initialization, regime]
uses: ["[[Epsilon-stationary point]]", "[[Oracle query complexity]]"]
quantity: ["[[Oracle query complexity]]"]
about: ["[[Lower bounds for nonconvex optimization]]"]
review: draft
---

Let $r \ge 3$, let the training objective have [[Bounded initial suboptimality of the training objective|bounded initial suboptimality]] by $\Delta$ and [[Higher-order smoothness of the training objective|Lipschitz derivatives up to order $r$]] with constants $V_1, \dots, V_r$, and suppose the target accuracy satisfies $\varepsilon \le (V_1^q / V_q)^{1/(q-1)}$ for every $q \in \{2, \dots, r\}$. Then every [[Deterministic first-order algorithm|deterministic first-order algorithm]] has [[Oracle query complexity|worst-case query complexity]] at least

$$c_r \, \Delta \, \min_{2 \le q \le r} \Bigl\{ V_1^{\frac{3}{5} - \frac{2}{5(q-1)}} \, V_q^{\frac{2}{5(q-1)}} \Bigr\} \, \varepsilon^{-8/5}$$

to reach an [[Epsilon-stationary point|$\varepsilon$-stationary point]], where $c_r > 0$ depends only on $r$. In particular, no deterministic first-order method can improve the $\varepsilon^{-8/5}$ dependence on the accuracy even when the objective has Lipschitz derivatives of every order.

```quote
There exist numerical constants $c,C\in\mathbb{R}_{+}$ and $\ell_{q}\leq e^{\frac{3q}{2}\log q+Cq}$ for every $q\in\mathbb{N}$ such
that the following lower bound holds.
Let $p\geq 2$, $p\in\mathbb{N}$,
and let $\Delta,L_{1},L_{2},\ldots,L_{p},\epsilon$ be
positive. Assume additionally
that $\epsilon\leq(L_{1}^{q}/L_{q})^{1/(q-1)}$ for each
$q\in\{2,\ldots,p\}$. Then

$$\mathcal{T}_{\epsilon}\big(\mathcal{A}^{(1)}_{\textnormal{{det}}}\cup\mathcal{A}^{(1)}_{\textnormal{{zr}}},\mathcal{F}_{1:p}(\Delta,L_{1},...,L_{p})\big)\geq c\cdot\Delta\cdot\min_{q\ \in\{2,\ldots,p\}}\left\{\left(\frac{L_{1}}{\ell_{1}}\right)^{\frac{3}{5}-\frac{2}{5(q-1)}}\left(\frac{L_{q}}{\ell_{q}}\right)^{\frac{2}{5(q-1)}}\right\}\epsilon^{-8/5}.$$

Moreover, for $p=2$,

$$\mathcal{T}_{\epsilon}\big(\mathcal{A}^{(1)}_{\textnormal{{det}}}\cup\mathcal{A}^{(1)}_{\textnormal{{zr}}},\mathcal{F}_{1:2}(\Delta,L_{1},L_{2})\big)\geq c\cdot\Delta\left(\frac{L_{1}}{\ell_{1}}\right)^{\frac{3}{7}}\left(\frac{L_{2}}{\ell_{2}}\right)^{\frac{2}{7}}{\epsilon^{-{12}/{7}}}.$$
```

> [!notation]
> - $c_r$ — the constant of the lower bound, depending at most on the derivative order $r$; the factors $\ell_q^{-1}$ of the source are absorbed into it.

## Proof

In the source, the general bound is Theorem 2, proved in Section 5.2 using a zero-chain construction with higher-order smoothness and an orthogonal invariance reduction from zero-respecting to deterministic first-order algorithms.

## Remarks

- The statement uses $r$ for the source's `p`, for the same reason as in [[Higher-order smoothness of the training objective]]: $p$ is the number of parameters in the wiki. The displayed lower bound is the first inequality of Theorem 2 of [[carmon2021lower]] with $p \ge 3$; the minimum over $q$ enters only through objective-dependent constants and leaves the exponent $\varepsilon^{-8/5}$ unchanged.
- The rate $\varepsilon^{-8/5}$ is close to the best known upper bound for deterministic first-order methods on such classes, which has an extra factor $\varepsilon^{-1/15}\log(1/\varepsilon)$ (Section 5). The source notes the hard functions are constructed in high dimension and that randomized first-order methods are not covered (Section 6.2).
- For $r=2$ the sharper exponent is $\varepsilon^{-12/7}$ ([[Deterministic first-order methods need at least epsilon to the minus twelve sevenths queries with a Lipschitz Hessian]]). For all-derivative algorithms, allowing higher derivatives brings the exponent below $8/5$ toward one ([[All-derivative algorithms need at least epsilon to the minus r plus one over r queries]]).
