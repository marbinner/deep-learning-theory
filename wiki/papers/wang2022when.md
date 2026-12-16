---
type: paper
title: "When and why PINNs fail to train: A neural tangent kernel perspective"
authors: [Sifan Wang, Xinling Yu, Paris Perdikaris]
year: 2022
venue: "Journal of Computational Physics, Vol. 448, 110768"
arxiv: "2007.14527"
summary: "Derives the neural tangent kernel of physics-informed neural networks, proves that in the infinite-width limit it converges to a deterministic kernel constant during training, and shows that the loss components converge at different rates."
review: draft
---

## What it shows

- Sections 2 and 3: the PINN loss and the gradient flow of its training, with the neural tangent kernel of the fully connected network written out for the residual of the partial differential equation, the initial and boundary conditions, and the data.
- Sections 4 and 5: the training error of each component of the loss decays at a rate set by its eigenvalue of the limiting kernel; a small eigenvalue means a component that is learned slowly, which the source reads as the mechanism behind the failure of PINNs to train some problems.
- Section 7: the source's experiments on one-dimensional and higher-dimensional problems report the convergence rates of the loss components and the effect of the weights of the loss terms on them.

## Limits

- The kernel result is for fully connected networks in the infinite-width limit trained by gradient flow; it is not a statement about finite networks, minibatches or adaptive optimizers, and the paper itself notes the gap between the two in its discussion.
- The paper gives a mechanism for the failure of training, not a guarantee that a given PINN converges: the convergence rates it derives are rates of the limiting kernel dynamics, and the experiments are on the problems the source chooses.