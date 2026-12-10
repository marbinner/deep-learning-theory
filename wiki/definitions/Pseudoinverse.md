---
type: definition
kind: object
aliases: [Moore-Penrose pseudoinverse, Pseudoinverse of a matrix]
summary: The matrix that takes the place of the inverse in the formula for the minimum-norm least squares fit.
source: "[[hastie2022surprises]]"
locator: "Section 2.2, Eq. (4)"
uses: ["[[Minimum-norm least squares estimator]]"]
models: ["[[Linear regression]]"]
review: draft
---

Let $X \in \mathbb{R}^{n \times p}$ collect the training inputs as its rows and let $y \in \mathbb{R}^n$ be the training labels. The **pseudoinverse** of the normal-equations matrix $X^\top X$ is the matrix $(X^\top X)^{+}$ through which the [[minimum-norm least squares estimator]] is written,

$$\hat\beta = (X^\top X)^{+} X^\top y .$$

When $X$ has full column rank, the pseudoinverse is the ordinary inverse $(X^\top X)^{-1}$, and the fit is the usual least squares estimator.

```quote
This can be equivalently written as $\hat{\beta}=(X^{T}X)^{+}X^{T}y$, where $(X^{T}X)^{+}$ is the pseudoinverse of $X^{T}X$. [...] When $X$ has full column rank the min-norm least squares estimator reduces to $\hat{\beta}=(X^{T}X)^{-1}X^{T}y$, the usual least squares estimator.
```

## Remarks

- Hastie et al. use the term here without defining it in general: they write the estimator with $(X^\top X)^{+}$ and call it the pseudoinverse of $X^\top X$. The general definition, through the [[Singular value decomposition]], belongs to the planned page of that name.
- The source writes the estimator as `\hat{\beta}` and the design matrix as $X$ with the training inputs as its rows, $X \in \mathbb{R}^{n \times p}$.
- When $X$ has rank $n$, which requires $p \ge n$, the estimator interpolates: every training label is reproduced exactly, whatever noise the labels carry [[hastie2022surprises]].