---
type: definition
kind: property
aliases: [Weyl's inequalities, Weyl's bound]
summary: "For symmetric matrices, each eigenvalue of the sum moves from the matching eigenvalue of the first matrix by at most the operator norm of the perturbation: the eigenvalues are Lipschitz in the matrix."
source: "[[yu2014useful]]"
locator: "Section 2, proof of Theorem 2, Eq. (5)"
review: draft
---

Let $A$ and $E$ be symmetric $n \times n$ matrices, and write $\alpha_j$ for the $j$-th largest eigenvalue of a symmetric matrix. **Weyl's inequality** says that for every $j$,

$$|\alpha_j(A + E) - \alpha_j(A)| \le \lVert E \rVert,$$

the operator norm of the perturbation, and more generally that the whole sorted lists of eigenvalues of $A + E$ and $A$ differ entrywise by at most $\lVert E \rVert$. The eigenvalues of a symmetric matrix are therefore Lipschitz functions of the matrix in the operator norm, with constant one, and an eigen-gap cannot close under a perturbation smaller than half of it: the sample eigenvalues on either side of a population block stay outside it. In the source, Weyl's inequality is used inside the proof of Theorem 2, to bound the Frobenius norm of the difference of the diagonal matrices of the block's eigenvalues by the square root of the block size times the operator norm of the perturbation, and in its argument for applying the theorem: with high probability a perturbation smaller than half the population gap keeps the sample eigenvalues on their side of the population gaps, so the population-gap condition of Theorem 2 implies the gap condition of Theorem 1 on that event.

```quote
$\displaystyle\leq d^{1/2}\|\hat{\Sigma}-\Sigma\|_{\mathrm{op}}+\|\hat{\Lambda}-\Lambda\|_{\mathrm{F}}\leq 2d^{1/2}\|\hat{\Sigma}-\Sigma\|_{\mathrm{op}},$ [...] where we have used Lemma 5 in the second inequality and Weyl's inequality (e.g. Stewart and Sun, 1990, Corollary 4.9) for the final bound.
```

> [!notation]
> - $E$ — a symmetric perturbation matrix, added to $A$.
> - $A$ — a symmetric matrix whose eigenvalues the perturbation moves.
> - $\alpha_j$ — the $j$-th largest eigenvalue of a symmetric matrix, as in $\alpha_j(A)$.

## Remarks

- The source states Weyl's inequality by reference — Stewart and Sun (1990), Corollary 4.9 — and uses it inside the proof of its Theorem 2; the statement above is the form the wiki uses, and the quote is the place in the source where the inequality is invoked. The source does not state the entrywise bound on the ordered eigenvalues in the paper itself; it cites the book. The full classical statement is in Stewart and Sun's book, which is the reference the wiki follows for the perturbation-theory facts of this page.
- The inequality is about eigenvalues of symmetric matrices; for general square matrices the same statement holds for singular values, with the operator norm on the right.
- Weyl's inequality bounds where the eigenvalues can move; it says nothing about the eigenvectors, which is what the Davis–Kahan theorems add.

## See also

- [[Symmetric matrix perturbation setting]] — the pair of matrices it is applied to.
- [[Eigenvalue gap]] — what a small perturbation cannot close.
