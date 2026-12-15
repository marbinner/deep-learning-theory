---
type: result
summary: For a representation with finite first moment and one-hot concept labels of positive probability, linear guardedness is equivalent to equal class-conditional means and to zero cross-covariance with the labels.
rigor: proved
kind: theorem
provenance: published
source: "[[belrose2023leace]]"
locator: "Section 3, Theorems 3.1, 3.3 and 3.4"
assumes: ["[[Representation with finite first moment]]", "[[One-hot concept labels with positive class probability]]", "[[A convex loss]]"]
independent-of: [architecture, initialization, algorithm, regime]
shows: ["[[Linear guardedness]]"]
review: draft
---

Let $x \in \mathbb{R}^d$ have a finite first moment and let $z \in \{0,1\}^k$ be one-hot concept labels with every class of positive probability. Then the following are equivalent:

- $x$ [[Linear guardedness|linearly guards]] $z$;
- for every loss convex in the predictor, the best constant predictor cannot be improved upon by an affine predictor;
- all class-conditional means $\mathbb{E}[x \mid z = e_j]$ equal the unconditional mean $\mathbb{E}[x]$;
- every component of $x$ has zero covariance with every component of $z$, that is $\operatorname{Cov}(x, z) = 0$.

Every affine predictor also has the same expected output in every class (statistical parity).

```quote
Our primary theoretical result is that the following conditions are all equivalent: [...] The data ${\mathrm{X}}$ linearly guards the labels ${\mathrm{Z}}$. (Definition 2.3) [...] For all convex losses $\color[rgb]{0,0,0}\mathcal{L}$, the trivially attainable loss is optimal on $({\mathrm{X}},{\mathrm{Z}})$. (Definition 2.2) [...] The class-conditional mean vectors $\mathbb{E}[{\mathrm{X}}\mid{\mathrm{Z}}=i]$ are equal to the unconditional mean $\mathbb{E}[{\mathrm{X}}]$. [...] Every component of ${\mathrm{X}}$ has zero covariance with every component of ${\mathrm{Z}}$.
```

> [!notation]
> - $e_j$ — the $j$-th standard basis vector of $\mathbb{R}^k$, the one-hot label of class $j$.

## Proof

The source proves the equivalence in Section 3 and its appendices. Equality of class-conditional means implies that no affine predictor beats the constant predictor against a convex loss by Jensen's inequality (Theorem 3.1, Section 3.1); for cross-entropy loss the optimality of the constant predictor forces the means to be equal through the first-order condition on the weights (Lemma 3.2 and Theorem 3.3, Section 3.2); and for one-hot labels with positive class probabilities, equal conditional means are equivalent to zero cross-covariance with every label coordinate (Theorem 3.4, Section 3.3). Appendix B shows the equivalence between guardedness and the optimality of the trivially attainable loss, and Appendix C shows the equivalence with statistical parity of every affine predictor.

## Remarks

- This is the characterization that makes linear guardedness a finite condition on the first two moments of the representation and its concept labels, rather than a condition on a search over predictors.
- The cross-covariance condition is the starting point for characterizing affine maps that produce linearly guarded representations in [[An affine erasure produces linearly guarded features if and only if it annihilates the cross-covariance]].
