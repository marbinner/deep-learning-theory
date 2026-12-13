---
type: result
summary: The inner maximization of adversarial training has many local maxima whose losses are well concentrated, and the source conjectures that no first-order attack finds significantly better ones than projected gradient descent.
rigor: empirical
provenance: published
source: "[[madry2019towards]]"
locator: "Section 3.1"
assumes: ["[[Inputs in the unit box]]", "[[Projected gradient descent adversary]]", "[[Cross-entropy loss]]"]
unreported: [target, initialization, regime]
architectures: ["[[Convolutional networks]]"]
about: ["[[Adversarial examples]]"]
supports: ["[[No first-order adversary beats projected gradient descent]]"]
review: draft
---

The inner maximization of [[Adversarial training]], finding the perturbation of highest loss inside the ball around an example, is treated by earlier work as intractable and linearized. Madry et al. measure it instead: on MNIST and CIFAR10, projected gradient descent from many random starts in the $\ell_\infty$ ball finds local maxima whose cross-entropy losses are well concentrated, without extreme outliers, over $10^5$ restarts per example (Figures 1 and 2 of the source). The maxima are distinct points — their pairwise $\ell_2$ distances are close to those of two random points in the ball and their angles close to $90^\circ$ — and along the segment between two of them the loss is convex, attaining its maximum at the endpoints and reduced by a constant factor in the middle, though still well above a random point. The source also finds adversarial perturbations with negative inner product with the gradient of the example, and correlation with the gradient direction that deteriorates as the perturbation grows, which it reads as evidence that the subspace view of adversarial examples does not capture all attacks.

```quote
Surprisingly, our experiments show that the inner problem is tractable after all, at least from the perspective of first-order methods. While there are many local maxima spread widely apart within $x_{i}+\mathcal{S}$, they tend to have very well-concentrated loss values.
```

## Method

Projected gradient descent is run from 20 uniformly random points in the $\ell_\infty$ ball around examples of the MNIST and CIFAR10 evaluation sets, for both standard-trained and adversarially trained networks (Figure 1); for the concentration measurement, $10^5$ restarts per example (Figure 2). The loss is the cross-entropy loss. The distances and angles between maxima are measured between all pairs of them, as the source describes.

## Remarks

- The concentration is an observation on these two data sets and these architectures. The source notes that its exploration does not preclude isolated maxima with much larger loss, and that a large number of random restarts did not find any.
- The source's claim that projected gradient descent is a universal first-order adversary is a conjecture of its own, stated in Section 3.2: "As long as the adversary only uses gradients of the loss function with respect to the input, we conjecture that it will not find significantly better local maxima than PGD." It is supported by the experiments of Section 5, in which a network trained against the adversary resists a wide range of other attacks.
- The gradients of the outer problem are taken at approximate maximizers of the inner one; Danskin's theorem guarantees descent only for continuously differentiable functions, and the source says its experiments suggest the gradients still work (Section 3.3).
