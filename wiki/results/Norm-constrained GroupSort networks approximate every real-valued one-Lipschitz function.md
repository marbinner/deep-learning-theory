---
type: result
summary: "For every norm exponent q, norm-constrained fully connected GroupSort networks with group size two are dense in the real-valued 1-Lipschitz functions on every compact subset of R^d with the L_q metric."
rigor: proved
kind: theorem
provenance: published
source: "[[anil2019sorting]]"
locator: "Theorem 3"
assumes: ["[[Norm-constrained GroupSort network]]", "[[Target is a real-valued one-Lipschitz function on a compact set]]"]
independent-of: [data, initialization, objective, algorithm, regime]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Fix $q \ge 1$. Let the target $f^\star$ be a real-valued 1-Lipschitz function on a compact set $Q \subset \mathbb{R}^d$ with the $\ell_q$ metric ([[Target is a real-valued one-Lipschitz function on a compact set]]), and let the approximating family be the norm-constrained GroupSort networks in $\mathcal{LN}_q$ ([[Norm-constrained GroupSort network]]): fully connected networks whose first weight matrix satisfies $\lVert W^{(1)} \rVert_{q,\infty}=1$, whose remaining weight matrices satisfy $\lVert W^{(l)} \rVert_\infty=1$, and whose GroupSort activations have group size two. Then the closure of $\mathcal{LN}_q$ is dense in the set of such targets in the uniform norm: for every $\varepsilon > 0$ there is a network $N \in \mathcal{LN}_q$ such that

$$\sup_{x \in Q} \lvert N(x) - f^\star(x) \rvert < \varepsilon.$$

```quote
Let $\mathcal{LN}_{p}$ denote the class of fully-connected networks whose first weight matrix satisfies $||{\mathbf{W}}_{1}||_{p,\infty}=1$, all other weight matrices satisfy $||{\mathbf{W}}||_{\infty}=1$, and GroupSort activations have a group size of 2. Let $X$ be a closed and bounded subset of $\mathbb{R}^{n}$ endowed with the $L_{p}$ metric. Then the closure of $\mathcal{LN}_{p}$ is dense in $C_{L}(X,\mathbb{R})$.
```

> [!notation]
> - $q$ — the norm exponent of the $\ell_q$ metric on the domain and of the mixed norm; the source writes it $p$, which the wiki reserves for the number of parameters.
> - $\varepsilon$ — the approximation accuracy in the uniform norm.
> - $N$ — the approximating network in the class $\mathcal{LN}_q$.

## Proof

The source's Section 6 and Appendix E: the class $\mathcal{LN}_q$ contains the affine 1-Lipschitz maps and separates points with compatible values; it is closed under taking pointwise maximum and minimum because two networks can be concatenated and their outputs combined with a GroupSort activation of group size two; the restricted Stone-Weierstrass theorem for lattices of 1-Lipschitz functions (Lemma 1 of the source) then gives density in the space of 1-Lipschitz functions.

## Remarks

- The source writes the norm exponent as `p`, the domain as a closed and bounded subset of $\mathbb{R}^n$, and the function space as `C_L(X,\mathbb{R})`; this note writes $q$, $Q\subset\mathbb{R}^d$, and states the condition as an assumption on the target.
- The theorem is scalar-valued. The source states after Theorem 3 an extension to vector-valued functions in the $L_\infty$ metric, and notes that the construction fails for 2-norm constrained weights, leaving open whether 2-norm constrained GroupSort networks are universal (after Theorem 3).
- Later work proves that GroupSort networks whose affine layers have spectral norm at most one are dense in the vector-valued 1-Lipschitz functions on every compact set ([[Nonexpansive residual, GroupSort, spline and absolute-value networks approximate every vector-valued Lipschitz function]]).
- The theorem is qualitative: it states no bound on the width or depth of the approximating network.
