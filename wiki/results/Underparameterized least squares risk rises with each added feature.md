---
type: result
summary: In the underparameterized regime, the excess risk of least squares on a growing number of features is non-decreasing, whatever the distribution of the data, and the increase can be made arbitrarily large.
rigor: proved
kind: theorem
provenance: published
source: "[[chen2021multiple]]"
locator: "Theorem 1 and Remark 1"
assumes: ["[[Gaussian label noise]]", "[[Linear regression (definition)]]", "[[Minimum-norm least squares estimator]]", "[[More samples than parameters]]"]
independent-of: [data, initialization]
excludes: ["[[Multiple descent of a risk curve]]"]
quantity: ["[[Out-of-sample prediction risk]]"]
models: ["[[Linear regression]]"]
review: draft
---

Consider [[Linear regression (definition)|linear regression]] on the first $d$ features of an input, with $n$ training examples and $d<n$, fitted by the [[minimum-norm least squares estimator]]. Let the labels carry [[Gaussian label noise|Gaussian noise]] of variance $\sigma^2$, and let $R_d$ be the [[out-of-sample prediction risk]] of the fit. Then $R_{d+1} \ge R_d$ whatever the distribution of the inputs and whatever the coefficient vector. Moreover, for every positive number $c$ there is a distribution of the inputs for which $R_{d+1} - R_d > c$.

```quote
#### Remark 1 .

In the underparametrized regime, if ${\mathcal{D}}$ is a continous distribution (our construction presented later satisfies this condition), the matrix $A$ has independent column almost surely. In this case, we have $A^{+}A=I$ and therefore the bias ${\mathbb{E}}\left[(x^{\top}(A^{+}A-I)\beta)^{2}\right]$ vanishes irrespective of $\beta$. [...] If $d<n$, we have $L_{d+1}\geq L_{d}$ irrespective of the data distribution. Moreover, for any $C>0$, there exists a distribution ${\mathcal{D}}$ such that $L_{d+1}-L_{d}>C$.
```

> [!notation]
> - $c$ — a positive number: the size of the increase that a distribution can produce.

## Proof

In the source, Section 4.1. The excess risk is the squared norm of the smallest vector that reproduces the test input from the training data, and adding a feature adds a constraint, so the set of vectors that reproduce it shrinks and the smallest norm cannot fall. The arbitrary increase is Theorem 4 of the source: a feature drawn from a trimodal Gaussian mixture with a small enough variance raises the risk by any prescribed amount.

## Remarks

- The source writes the excess risk as `L_d`; this note writes $R_d$, because $L$ is the depth in the wiki.
- The theorem is about the number of features $d$, which is also the number of parameters of the linear model.
- The risk does not depend on the coefficient vector because in the underparameterized regime the bias vanishes and only the variance remains (Remark 1 of the source).
- This is the part of the curve below the interpolation threshold: it can rise, but it cannot turn down, so it has no local maximum there.
