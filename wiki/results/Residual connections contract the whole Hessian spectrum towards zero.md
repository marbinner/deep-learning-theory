---
type: result
summary: At step 40,000 of training a Resnet-32 on CIFAR-10 with residual connections has a Hessian whose eigenvalues all contract towards zero next to the same network without them, which then looks the smoother of the two.
rigor: empirical
provenance: published
source: "[[ghorbani2019investigation]]"
locator: "Section 3, Figure 5"
assumes: ["[[CIFAR-10]]", "[[Spectrum measured on the cross-entropy loss of a classifying network]]", "[[Hessian measured at an iterate on the full-batch loss]]", "[[The full Hessian, not a block of it or a Gauss-Newton approximation]]", "[[A classifying network trained by stochastic gradient descent with momentum]]", "[[Spectrum estimated by Lanczos quadrature, not computed exactly]]"]
uses: ["[[Residual connection]]"]
unreported: [initialization]
architectures: ["[[Convolutional networks]]"]
about: ["[[Residual connections]]", "[[Hessian spectrum]]"]
contradicts: ["[[Removing the shortcuts of a residual network makes its loss surface chaotic at depth]]"]
review: draft
---

Estimate the whole spectrum of the Hessian of the training loss of a Resnet-32 on CIFAR-10 at step 40,000 of training, once with residual connections and once without them, and the two differ in the opposite direction from what the pictures of the loss surface suggest: all the eigenvalues contract substantially towards zero in the network with the connections, so that on this measure the Hessian without residual connections is the smoother of the two ([[ghorbani2019investigation]], Figure 5). The paper offers this as evidence against the reading of [[li2018visualizing]] that residual connections smooth the optimization landscape, and says that it cannot conclusively refute a hypothesis in the space it has.

```quote
Finally, Li et al. [19] recently hypothesized that adding residual connections significantly smooths the optimization landscape, producing a series of compelling two-dimensional visualizations. We compared a Resnet-32 with and without residual connections, and we observe in Figure 5 that all eigenvalues contract substantially towards zero. This is contrary to the visualizations of Li et al.
```

## Method

The model is a standard Resnet-32 with $4.6\times10^5$ parameters on CIFAR-10, trained with stochastic gradient descent at a batch size of 128 and a learning rate decayed from 0.1 by factors of ten at steps 40k, 60k and 80k, with label smoothing of 0.1; the version without residual connections is the same network with the shortcuts removed. Each spectrum is estimated by stochastic Lanczos quadrature with reorthogonalization from the Hessian of the loss averaged over the whole training set at the iterate of step 40,000, and the two densities are compared on the same plot.

## Remarks

- This is one comparison at one step of one run of one architecture, of two spectra drawn as densities. The paper says of its whole section that it cannot conclusively prove or refute even a single hypothesis within its space constraints.
- The two statements are not about the same quantity and do not have to agree. [[Removing the shortcuts of a residual network makes its loss surface chaotic at depth]] draws sections of the loss surface in a plane through a trained minimum and reports that the contours of the deep network without shortcuts are irregular; this one reports where the eigenvalues of the Hessian at one iterate sit. A surface can look rugged along the directions towards other minima and still have a spectrum concentrated near zero.
- The comparison is of two networks whose weights differ as well as their connections, since each is trained on its own; the paper does not say how the two were matched beyond the architecture.
- The scale of the eigenvalues depends on the parameterization, which the paper notes elsewhere for batch-normalized networks; a contraction towards zero of the whole spectrum is a statement about the Hessian as computed here and not about the shape of the loss.