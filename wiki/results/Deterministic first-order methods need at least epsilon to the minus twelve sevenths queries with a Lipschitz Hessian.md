---
type: result
summary: Deterministic first-order methods on a nonconvex objective with Lipschitz first and second derivatives need at least order Delta V_1 to the three sevenths V_2 to the two sevenths epsilon to the minus twelve sevenths queries.
rigor: proved
kind: theorem
provenance: published
source: "[[carmon2021lower]]"
locator: "Theorem 2, the case p=2"
assumes: ["[[Deterministic first-order algorithm]]", "[[Bounded initial suboptimality of the training objective]]", "[[Higher-order smoothness of the training objective]]"]
independent-of: [data, target, architecture, initialization, regime]
uses: ["[[Epsilon-stationary point]]", "[[Oracle query complexity]]"]
quantity: ["[[Oracle query complexity]]"]
about: ["[[Lower bounds for nonconvex optimization]]"]
review: draft
---

Let the training objective have [[Bounded initial suboptimality of the training objective|bounded initial suboptimality]] by $\Delta$ and [[Higher-order smoothness of the training objective|Lipschitz gradient and Hessian]] with constants $V_1$ and $V_2$, and suppose the target accuracy satisfies $\varepsilon \le V_1^2 / V_2$. Then every [[Deterministic first-order algorithm|deterministic first-order algorithm]] has [[Oracle query complexity|worst-case query complexity]] at least order

$$c \, \Delta \, V_1^{3/7} \, V_2^{2/7} \, \varepsilon^{-12/7}$$

to reach an [[Epsilon-stationary point|$\varepsilon$-stationary point]], for an absolute constant $c > 0$. The same bound holds for all deterministic first-order algorithms, and also for the smaller, structurally restricted class of zero-respecting algorithms treated in the source.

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
> - $c$ — an absolute constant of the lower bound; the numerical factors $\ell_q^{-1}$ of the source are absorbed into it.

## Proof

In the source, the bound is proved in Section 5.2 by a first-order zero-chain construction and the orthogonal invariance reduction from zero-respecting to all deterministic first-order algorithms; the case $p=2$ is the second displayed inequality of Theorem 2.

## Remarks

- The source's function class $\mathcal{F}_{1:p}$ requires infinitely differentiable functions with $L_q$-Lipschitz $q$-th derivative for every $q \le p$, $p=2$ here, and initial suboptimality at most $\Delta$; the wiki constants are $V_1=L_1$ and $V_2=L_2$. The assumption $\varepsilon \le V_1^2/V_2$ is the source's condition for $q=2$.
- The bound is for deterministic first-order methods, not for randomized methods; the source states the randomized extension is open (Section 6.2). For the all-derivative class including randomized algorithms, the weaker rate $\Omega(\varepsilon^{-3/2})$ is [[All-derivative algorithms need at least epsilon to the minus r plus one over r queries]] with $r=2$.
- The known upper bound for first-order methods on this class is larger than the lower bound by a factor $\varepsilon^{-1/28}\log(1/\varepsilon)$ (Section 5); the paper does not close this gap.
