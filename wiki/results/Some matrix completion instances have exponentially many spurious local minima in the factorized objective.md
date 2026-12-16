---
type: result
summary: There are matrix completion instances with a unique global solution whose factorized squared-error objective has exponentially many spurious local minima.
rigor: proved
kind: theorem
provenance: published
source: "[[yalcin2021factorization]]"
locator: "Theorem 1 and Corollary 1"
assumes: ["[[Matrix factorization regression]]", "[[Low-rank positive semidefinite target matrix]]"]
independent-of: [initialization, algorithm, regime]
shows: ["[[Spurious local minimum]]"]
models: ["[[Matrix factorization]]"]
review: draft
---

There is a graph on $D$ vertices and a matrix completion instance on $D \times D$ matrices, with a [[Low-rank positive semidefinite target matrix|positive semidefinite target $Z^\star$ of rank one]] that is the unique global solution of the completion problem and that a graph-theoretic algorithm finds in polynomial time, such that the factorized objective

$$f(U) = \lVert P_{\mathcal{I}}(Z^\star - U U^\top) \rVert_{\mathrm{F}}^2 , \qquad U \in \mathbb{R}^{D \times 1} ,$$

where $\mathcal{I}$ is the set of observed entries that the graph induces, has at least $2^{D-1} - 2$ [[Spurious local minimum|spurious local minima]].

```quote
There exist a graph $\mathcal{G}$ and an instance in $\mathcal{L}(\mathcal{G},n,1)$ such that problem (2) has $2^{n-1}-2$ spurious solutions. In addition, there exist a graph $\mathcal{G}$ and an instance in $\mathcal{L}(\mathcal{G},n,1)$ with $|\Omega|=n^{2}-2$ such that the problem (2) has spurious solutions.
```

```figure
id: exponential-spurious-local-minima
title: Lower bound of 2^(*D*−1) − 2 spurious local minima against side length *D*
about: Corollary 1 of Yalcin, Zhang, Lavaei and Sojoudi (2021), "Factorization Approach for Low-complexity Matrix Completion Problems: Exponential Number of Spurious Solutions and Failure of Gradient Methods" (arXiv:2110.10279): there exist a graph and a rank-one matrix completion instance on D by D matrices whose factorized objective has at least 2^(D−1) − 2 spurious local minima. The curve is that count for integer side length D from 3 to 13, on a logarithmic vertical axis; it is the formula of the corollary, not a simulation.
x: side length *D* | 3 .. 13
y: spurious local minima, lower bound | 1 .. 4096 | log
series: 2^(*D*−1) − 2 | 2^(x - 1) - 2
```

> [!notation]
> - $\mathcal{I}$ — the set of observed entries of the target.
> - $P_{\mathcal{I}}$ — the operator that keeps the entries in $\mathcal{I}$ and sets the others to zero.
> - $\mathrm{F}$ — the label of the Frobenius norm, in $\lVert \cdot \rVert_{\mathrm{F}}$.

## Proof

In the source, Sections 2.3 and Appendix A.3 and A.4. The construction starts from a rank-one target whose factor vector is nonzero on a maximal independent set of the graph and zero outside it. For Corollary 1 the graph is the star graph on $D$ vertices with self-loops on its $D-1$ leaves, so the unperturbed objective has $2^{D-1}$ global minima. A small generic perturbation of the target makes one of them the unique global minimum, up to a sign; the implicit function theorem turns each of the others into a strict local minimum of the perturbed problem, so the objective has $2^{D-1}-2$ spurious local minima.

## Remarks

- The instance has a deterministic pattern of observations, induced by the graph: an edge means that the corresponding entry is observed. The paper shows that its instances satisfy the incoherence condition with a constant parameter (Section 2.2), so incoherence alone does not make the landscape benign; the observation pattern is deterministic and the factorized objective carries no penalty on the rows of the factor.
- The statement is an existence statement. It shows that the factorization can have spurious local minima, and it does not say that every instance outside the conditions of the positive theorems has them.
- The paper also proves that for the rank-one case most gradient-based methods from a random initialization converge to a spurious local minimum with probability at least $1 - O(2^{-D/2})$ (Theorem 4), and its experiments report the same failure for higher rank.
- The source writes the side of the matrix as `n`; this note writes $D$, as [[Matrix factorization (definition)]] does, and it writes the set of observed entries `\Omega` as $\mathcal{I}$ because $\Omega$ is the wiki's symbol for orders of growth.
