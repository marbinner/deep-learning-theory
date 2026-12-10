---
type: result
summary: In a network without batch normalization, almost all of the energy of the mini-batch gradient lies in the subspace spanned by the leading Hessian eigenvectors, and the same does not hold with batch normalization.
rigor: empirical
provenance: published
source: "[[ghorbani2019investigation]]"
locator: "Section 4.1, Figures 10 and 11"
about: ["[[Hessian spectrum]]"]
assumes: ["[[Hessian measured at an iterate on the full-batch loss]]", "[[The full Hessian, not a block of it or a Gauss-Newton approximation]]", "[[A classifying network trained by stochastic gradient descent with momentum]]", "[[Spectrum estimated by Lanczos quadrature, not computed exactly]]"]
unreported: [data, target, initialization]
architectures: ["[[Convolutional networks]]"]
review: draft
---

For a Resnet-32 on CIFAR-10 trained without batch normalization, almost all of the variance of the gradient lies in the subspace spanned by the ten dominant Hessian eigenvectors, throughout the optimization. The paper also reports that the outlier subspaces of the Hessian and of the covariance of the stochastic gradients mostly coincide, $99\%$ of the energy of the outlier Hessian eigenvectors lying in the outlier subspace of the covariance, and that introducing batch normalization makes that concentration of the gradient energy subside substantially.

```quote
Almost all the variance of the gradient of the non-BN model is in this subspace.[...] In addition, we numerically verify that the outlier subspaces of $H$ and $\Sigma$ mostly coincide: throughout the optimization, for a Resnet-32, $99\%$ of the energy of the outlier Hessian eigenvectors lie in the outlier subspace of $\Sigma(t)$.
```

> [!notation]
> - $P$ — the orthogonal projection onto the subspace spanned by the ten dominant Hessian eigenvectors.

## Method

The model is a standard Resnet-32 with 460,000 parameters on CIFAR-10 trained with stochastic gradient descent at a batch size of 128. Figure 11 of the source plots, at each of a set of steps, the squared norm of the projection of the gradient onto the subspace spanned by the ten dominant eigenvectors of the Hessian, divided by the squared norm of the gradient, with $P$ that projection; the source calls the quantity the variance of the gradient and says that almost all of it lies in the subspace for the model without batch normalization. The covariance of the stochastic gradients is estimated the same way, and its spectrum is compared with that of the Hessian.

## Remarks

- This is the observation that [[ghorbani2019investigation]] attributes to earlier work on gradients spanning the top Hessian eigenvectors, and reproduces on its own architecture; it is stated here for that architecture and setting, and not as a general property of trained networks.
- The paper's argument from it is that a gradient with almost no component in the flat directions of the loss makes little progress along them, and it reads the near-orthogonality of the gradient to the path towards the optimum as further evidence. Neither is a theorem.
- Appendix E of the paper proves that on a quadratic loss with stochastic gradients, a learning rate of a fixed fraction of the inverse of the largest eigenvalue makes the squared update along an eigenvector of the Hessian grow as the square of the ratio of its eigenvalue to the largest one, times the noise variance in that direction. That is a statement about a linear iteration on a quadratic, and not about a trained network.