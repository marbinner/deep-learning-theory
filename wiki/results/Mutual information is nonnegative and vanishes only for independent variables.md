---
type: result
summary: The mutual information between two random variables is never negative, and it is zero exactly when they are independent.
rigor: proved
kind: corollary
provenance: published
source: "[[chodrow2017divergence]]"
locator: "Corrolary 1"
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
quantity: ["[[Mutual information]]"]
uses: ["[[Mutual information]]", "[[Gibbs' inequality]]"]
about: ["[[Information theory basics]]"]
review: draft
---

Let $U$ and $V$ be random variables with values in finite sets, joint distribution $\mu_{UV}$ and marginals $\mu_U$ and $\mu_V$. Then

$$\mathrm{I}(U;V) \ge 0 ,$$

with equality if and only if $U$ and $V$ are independent, that is, if and only if $\mu_{UV} = \mu_U \otimes \mu_V$.

```quote
#### Corrolary 1 . $I(X,Y)\geq 0$, with equality if and only if $X$ and $Y$ are independent.
```

## Proof

In the source. The mutual information is the divergence of the product of the marginals from the joint distribution, and [[Gibbs' inequality]] says that a divergence is nonnegative and zero only when the two distributions are equal. Equality therefore holds exactly when the joint distribution is the product of the marginals, which is the definition of independence.

## Remarks

- The source spells the heading `Corrolary`, and the wiki keeps its words in the quote and spells the kind `corollary`.
- The result is what makes the mutual information a measure of dependence: it is zero for independent variables and positive for every other pair, unlike the correlation coefficient, which can vanish for dependent variables. The source makes this comparison after the corollary.
- The quantity is symmetric, $\mathrm{I}(U;V) = \mathrm{I}(V;U)$, since the joint distribution and the product of the marginals are symmetric (the source's Corollary 2).
