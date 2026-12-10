---
type: paper
title: "A Theory of Neural Tangent Kernel Alignment and Its Influence on Training"
authors: [Haozhe Shan, Blake Bordelon]
year: 2021
venue: arXiv preprint
arxiv: "2105.14301"
summary: "A theory of how the neural tangent kernel aligns with the target during training, in a model of optimal feature evolution, in deep linear networks and in two-layer ReLU networks."
review: draft
---

## What it shows

- Defines kernel-target alignment as the cosine between the tangent kernel on the training inputs and the label kernel $yy^\top$, and reports that it rises during training in trained networks (Section 3, Figure 1).
- Studies a model of optimal feature evolution in which the features are updated to reduce the next step's loss, and shows that a positive feature learning rate accelerates the fall of the loss and drives the final kernel towards the initial kernel plus a multiple of the label kernel (Section 4.1, Eq. (7)).
- Derives the tangent kernel of a deep linear network trained from a small initialization, and finds a final kernel proportional to $L yy^\top + K_0$, with the target term growing with depth (Section 5.1, Eq. (12)).
- Gives an approximate theory of alignment in a two-layer ReLU network, in which the readout block of the kernel grows fastest in the direction of the labels while the first-layer block grows isotropically (Section 6.1, Eq. (16)).
- Reports kernel specialization in networks with several output heads: each diagonal subkernel aligns more with its own target than with the others, in a two-layer ReLU network on MNIST and a convolutional network on CIFAR-10 (Section 4.3, Figure 3), and analyzes it in a two-layer network on a mixture of Gaussians and on MNIST (Section 6.2, Figure 7).

## Limits

- The two-layer ReLU analysis rests on three assumptions the authors state as heuristic: that the signs of the pre-activations do not change during training and that $y^\top f(t) > 0$ at all times (Section 6), and that the activation derivatives are uncorrelated with the readout-weighted features (Appendix D.1, Eq. (59)).
- The authors say that the derivations rely on heuristic assumptions and ansatzes that should be made rigorous, and that the analysis is for the squared loss and for the simple data structures they choose (Limitations and Future Directions).
- The analysis is of the kernel on the training inputs, the $n \times n$ Gram matrix, and the authors say that how alignment affects generalization on the test set is left open (Limitations and Future Directions).
- The experiments use a fixed learning rate; the MNIST and two-layer runs are full-batch gradient descent, while the CIFAR-10 runs use stochastic gradient descent (Appendix E). They include a two-hidden-layer network of width 500 on 1000 MNIST examples, a two-layer network of width 2000 on 100 examples, and a Wide ResNet on 100 CIFAR-10 images.
