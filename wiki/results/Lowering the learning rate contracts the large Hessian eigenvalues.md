---
type: result
summary: Lowering the learning rate of a Resnet-32 during training contracts the large eigenvalues of its Hessian, contrary to the expectation that a lower learning rate finds a sharper optimum.
rigor: empirical
provenance: published
source: "[[ghorbani2019investigation]]"
locator: "Section 3 and Figure 4"
assumes: ["[[Hessian measured at an iterate on the full-batch loss]]", "[[The full Hessian, not a block of it or a Gauss-Newton approximation]]", "[[A classifying network trained by stochastic gradient descent with momentum]]", "[[Spectrum estimated by Lanczos quadrature, not computed exactly]]"]
unreported: [data, target, initialization]
architectures: ["[[Convolutional networks]]"]
review: draft
---

The spectral density of a Resnet-32 on CIFAR-10 immediately before and immediately after a drop of the learning rate at step 40,000 was compared. After the drop the large eigenvalues contract substantially, and the density is lower at every value of the eigenvalue except in a tiny ball around zero. The paper reports that the spectrum is stable before and after the drop, so the change is not a transient.

```quote
In fact, we find the exact opposite to be true in Figure 4 – not only do the large eigenvalues contract substantially after the learning rate drop at 40k steps, we have a lower density at all values of $\lambda$ except in a tiny ball around 0.
```

## Method

The model is a standard Resnet-32 with 460,000 parameters on CIFAR-10, trained with stochastic gradient descent at a batch size of 128, with the learning rate decayed from 0.1 by factors of ten at steps 40k, 60k and 80k. The two spectra are estimated by stochastic Lanczos quadrature from the iterates on either side of the drop.

## Remarks

- The result is a measurement at one drop in one run of one architecture. The paper says it cannot conclusively prove or refute a hypothesis in the space it has, and offers this as strong evidence against the version of the hypothesis it tests.
- The hypothesis tested is that a lower learning rate corresponds to a sharper optimum, which the paper states as coming from earlier work on flat and sharp minima.
- [[Batch normalisation keeps the Hessian free of large outliers]] reports the same architecture at the same step; the contraction of the eigenvalues here is measured on the model with batch normalization.