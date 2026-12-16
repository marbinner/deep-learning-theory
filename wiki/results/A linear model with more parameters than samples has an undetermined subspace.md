---
type: result
summary: In Bayesian linear regression with an isotropic prior and more parameters than samples, the posterior has a subspace of dimension parameters minus samples in which its variance is the prior variance.
rigor: proved
kind: theorem
provenance: published
source: "[[maddox2020rethinking]]"
locator: "Theorem 4.1, Appendix D.1"
assumes: ["[[Centred Gaussian prior on the parameters]]", "[[More parameters than samples]]", "[[Linear regression (definition)]]", "[[Gaussian label noise]]"]
independent-of: [data, algorithm]
review: draft
---

Let $\Phi \in \mathbb{R}^{n \times p}$ be a feature map of $n$ observations with $n < p$, and let the parameters $\beta \in \mathbb{R}^{p}$ have the isotropic prior $\mathcal{N}(0, \alpha^{2} I_p)$ under the model $y \sim \mathcal{N}(\Phi \beta, \sigma^{2} I_n)$. Then the posterior distribution of $\beta$ has a $(p - n)$-dimensional subspace in which the variance is identical to the prior variance: the data determine at most $n$ directions of parameter space, and in the remaining $p - n$ the posterior has not contracted from the prior. The source states the same for generalized linear models with an isotropic prior: there is a $k-n$ dimensional subspace in which the posterior variance is identical to the prior variance (Theorem D.1).

```quote
Let $\Phi=\Phi(x)\in\mathbb{R}^{n\times k}$ be a feature map of $n$ data observations, $x$, with $n<k$ and assign isotropic prior $\beta\sim\mathcal{N}(0_{k},\alpha^{2}I_{k})$ for parameters $\beta\in\mathbb{R}^{k}$. Assuming a model of the form $y\sim\mathcal{N}(\Phi\beta,\sigma^{2}I_{n})$ the posterior distribution of $\beta$ has a $k-n$ directional subspace in which the variance is identical to the prior variance.
```

> [!notation]
> - $\Phi$ — the feature map: the matrix whose rows are the features of the $n$ observations, of size $n \times p$ here.
> - $\beta$ — the parameters of the linear model, one per feature.
> - $\alpha$ — the standard deviation of the isotropic Gaussian prior on the parameters.
> - $\gamma_i$ — the $i$-th non-zero eigenvalue of $\Phi^\top \Phi / \sigma^2$ in the proof.

## Proof

The source proves it in Appendix D.1: the posterior covariance is $(\Phi^\top \Phi / \sigma^2 + \alpha^{-2} I)^{-1}$, whose eigenvalues are $(\gamma_i + \alpha^{-2})^{-1}$ over the $n$ non-zero eigenvalues $\gamma_i$ of $\Phi^\top \Phi / \sigma^2$ and $\alpha^2$ over the remaining $p - n$; the Gram matrix has rank at most $n$, so at least $p - n$ eigenvalues keep the prior value $\alpha^2$. The statement in Appendix D.1 writes the dimension as $p-k$, which is a misprint for $k-n$ in the paper's own notation ($k$ features, $n$ observations, $n<k$); Theorem 4.1 states it correctly.

## Remarks

- The source writes the number of features as `k` and the prior variance as `S_0`; this wiki writes $p$ for the parameter count.
- The theorem is about the posterior of a Bayesian linear model, not about a trained network. The source states it as motivation for reading the effective dimensionality of the Hessian as the number of parameters the data have determined, and demonstrates the trend experimentally on a Bayesian neural network ([[maddox2020rethinking]], Section 4.2).
- The source's Theorem 4.2 says that in the same setting the minimal eigenvectors of the Hessian define a $(p-n)$-dimensional subspace in which parameters can be perturbed without changing the training predictions in function space (Appendix D.2).