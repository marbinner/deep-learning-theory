---
type: paper
title: "Self-Stabilization: The Implicit Bias of Gradient Descent at the Edge of Stability"
authors: [Alex Damian, Eshaan Nichani, Jason D. Lee]
year: 2023
venue: "International Conference on Learning Representations (ICLR) 2023"
arxiv: "2209.15594"
summary: Explains the edge of stability by a cubic term that lowers the sharpness when the iterates grow along the top Hessian eigenvector, and proves that gradient descent then tracks projected gradient descent.
review: draft
---

## What it shows

- If the top Hessian eigenvalue is unique, the gradient of the sharpness is the third derivative of the loss evaluated twice on the top eigenvector.
- As the iterates diverge along the top eigenvector, this cubic term pushes them in the direction that decreases the sharpness. The paper calls this [[self-stabilization]].
- For a model loss, a four-stage heuristic derivation gives a two-dimensional dynamical system for the displacement along the top eigenvector and the change in sharpness.
- Under assumptions on the loss and on the trajectory, the paper proves that gradient descent stays close to projected gradient descent on the stable set, where the sharpness is at most $2/\eta$ and the gradient has no component along the top eigenvector.
- The paper verifies its predictions on an MLP, a CNN, a ResNet18 and a transformer, with mean squared error and cross-entropy or logistic loss.

## Limits

- The proof assumes a single unstable eigenvalue and progressive sharpening along the constrained trajectory, and makes further smoothness and non-worst-case assumptions.
- The authors verify the assumptions empirically rather than deriving them.
- The paper does not explain why progressive sharpening occurs; it takes it as an assumption.
- The dynamics with several unstable eigenvalues are left to future work.
