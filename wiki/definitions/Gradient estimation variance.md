---
type: definition
kind: quantity
summary: The variance of a stochastic gradient estimator over its random perturbations, mini-batch draws and inputs.
source: "[[ren2023scaling]]"
locator: "Section 3.4 and Appendix 9, Lemma 1"
review: draft
---

The **gradient estimation variance** of a stochastic gradient estimator $\hat g$ is the variance of $\hat g$ over its random perturbations, mini-batch draws and inputs:

$$\operatorname{Var}(\hat g).$$

> [!notation]
> - $\hat g$ — the stochastic gradient estimator whose variance is measured.

```quote
#### Lemma 1 .

The variance of the gradient estimator can be decomposed into three parts:
$\Var\left(g(w_{ij})|x\right)=Z_{1}+Z_{2}+Z_{3}$, where
$Z_{1}=\frac{1}{N}V_{1}\Var_{x}\left(\nabla w_{ij}\rvert_{x}\right)$,
$Z_{2}=\frac{1}{N}\Exp_{x}\left[\Var_{v}\left(\left.g(w_{ij})\right\rvert x\right)\right]$,

$Z_{3}=\frac{1}{N^{2}}\Exp_{B}\left[\sum_{x^{(n)}\in B}\sum_{x^{(m)}\in B\setminus\{x^{(n)}\}}\Cov_{v}(\left.g(w_{ij})\right\rvert x^{(n)},\left.g(w_{ij})\right\rvert x^{(m)})\right]$.
```

## Remarks

The source decomposes this variance into three terms: one from the variation of the true gradient across inputs, one from the perturbation noise, and one from correlation between perturbations of different examples in the same mini-batch.
