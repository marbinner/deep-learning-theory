---
type: result
summary: On Rotated MNIST, a plain convolutional network whose input is first mapped by a canonicalization network learned end-to-end reaches a lower test error than the same network with a frozen, heuristic or optimization-based canonicalization.
rigor: empirical
provenance: published
source: "[[kaba2023equivariance]]"
locator: "Section 5.1, Table 1"
assumes: ["[[Rotated MNIST]]"]
models: []
architectures: ["[[Convolutional networks]]"]
unreported: [initialization, objective, regime]
about: ["[[Learned equivariance]]"]
review: draft
---

Classify the images of [[Rotated MNIST]] — each rotated by a random angle — with a CNN whose input is first turned into a canonical representation by a canonicalization network trained together with it end-to-end. In the source's Table 1, the test error of the plain CNN baseline is $4.90\%$; with the learned canonicalization at the order-$4$ and order-$64$ groups of rotations by multiples of $90$ degrees it falls to $2.41\%$ and $1.99\%$. Holding the canonicalization fixed at its initialization gives $3.91\%$, finding the orientation by principal component analysis gives $3.35\%$, and optimizing the canonicalization by gradient descent gives $3.35\%$: learning the canonicalization beats every fixed and heuristic version of it.

```quote
We see that using a fixed canonicalization function technique like PCA or canonicalization function with frozen parameters improves performance over the CNN baseline. Learning the canonicalization function provides a significant performance improvement.
```

## Method

Section 5.1 of [[kaba2023equivariance]] and its Tables 1 and 2. The prediction network is a CNN; the canonicalization network is a shallow group convolutional network — the group of rotations by multiples of $90$ degrees, of order $4$ or $64$ — with a lifting layer whose filters are the size of the input image, a rectified linear nonlinearity, and group equivariant layers with $1 \times 1$ filters. The error rates are the mean test error over runs, with the standard deviation the source reports: CNN (base) $4.90 \pm 0.20$, learned canonicalization of order $4$ $2.41 \pm 0.10$, of order $64$ $1.99 \pm 0.10$, frozen at initialization (order $4$) $3.91 \pm 0.12$, by principal component analysis $3.35 \pm 0.21$, by gradient descent $3.35 \pm 0.00$. A separate ablation (Table 2 of the source) trains the canonicalization with the CNN and then reinitializes and trains the prediction network from scratch with the canonicalization frozen: the error is $2.05\%$, close to the end-to-end $1.99\%$ and well below the $3.30\%$ of a CNN trained with random rotation augmentation, which the source reads as evidence that the canonicalization learned is itself meaningful rather than an implicit augmentation.

## Remarks

- The equivariance of the whole model is exact only in so far as the canonicalization is itself equivariant: the source's framework makes the composed function equivariant when the canonicalization satisfies its equivariance condition (its Theorem 3.1), and nothing in the experiment checks that a learned canonicalization satisfies it exactly.
- The source does not report the initialization or the loss, so `unreported` names those parts of the setup; the training details it refers to are in its Section G.1.
- The numbers are one dataset and one architecture family: the same comparison on the prediction of the motion of a small number of charged particles under their Coulomb force, on point cloud classification and on part segmentation is in Sections 5.2 and 5.3 of the source, and is not repeated here.
- This is a comparison of test errors, not a measurement of learned equivariance in the sense of [[Learned equivariance of a feature map]]; the source's claim is about the accuracy an equivariant-by-construction model reaches, not about how equivariant its intermediate features are.