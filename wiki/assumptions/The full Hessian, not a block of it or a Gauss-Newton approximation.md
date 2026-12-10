---
type: assumption
summary: The spectrum is that of the whole Hessian of the training loss, and not of a block of it, of a Gauss-Newton approximation, or of a Hessian-vector product.
axis: objective
source: "[[papyan2018full]]"
locator: "Equation 1"
review: draft
---

The operator whose spectrum is measured is the Hessian of the training loss with respect to every parameter, and not a block of it, not its Gauss-Newton approximation, and not a matrix that only approximates it.

```quote
Our goal is to investigate the Hessian of the loss averaged over the training and testing data,
$$\text{Hess}(\theta)=\text{Ave}_{i,c}\left\{\partialderivative[2]{\ell( f(x_{i,c}; \theta), y_c )}{\theta}\right\}$$
```

## Remarks

- [[sagun2016eigenvalues]] and [[sagun2017empirical]] measure the exact Hessian of a small network, so their statements meet this condition; [[sagun2017empirical]] also studies the generalized Gauss-Newton decomposition of the same Hessian, and its statements about that decomposition are about a different operator.
- [[papyan2018full]] and [[papyan2019measurements]] study the spectrum of the Hessian together with the spectra of the two terms of its Gauss-Newton decomposition. Their statements about the terms are about those terms and not about the Hessian.
- A per-example or per-batch Hessian is a different operator again, excluded by [[Hessian measured at an iterate on the full-batch loss]].