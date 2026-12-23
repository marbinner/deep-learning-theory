---
type: paper
title: "Embedding principle of homogeneous neural network for classification problem"
authors: [Jiahan Zhang, Yaoyu Zhang, Tao Luo]
year: 2025
venue: "Advances in Neural Information Processing Systems 38 (NeurIPS 2025)"
arxiv: "2505.12419"
doi: "10.52202/085713-0474"
summary: "Splitting a unit of a homogeneous network into rescaled copies maps the gradient flow of the narrow network, and the limits of its direction, onto those of a wider one."
review: draft
---

## What it shows

- **Neuron splitting** (Definition 4.6). One unit of a hidden layer is replaced by several copies. Copy $i$ has the incoming and the outgoing weights of the old unit, both multiplied by $c_i\ge0$, with $\sum_i c_i^2=1$. The map $T$ from the old parameters to the new ones is linear and keeps the norm and the output of the network (Theorem 4.8). Appendix C treats the channels of a convolutional network in the same way.
- **Theorem 5.2.** The networks are positively homogeneous in their parameters and locally Lipschitz, and the chain rule holds for their generalized gradients. The loss is a sum of $\ell(y_if(x_i;\theta))$ over the examples of a problem with two classes, with $\ell$ continuously differentiable and non-increasing. Let $\theta(t)$ and $\vartheta(t)$ be the gradient flows of the narrow and the wide network. If $\vartheta(0)=T\theta(0)$, then $\vartheta(t)=T\theta(t)$ for all $t\ge0$, provided that the solutions exist.
- Since $T$ keeps the output, the two networks compute the same function at every time.
- **Theorem 5.4**: $T$ also maps the limit points of the direction of $\theta(t)$ onto those of $\vartheta(t)$.
- The static counterpart is that $T$ maps the points that satisfy the first-order conditions of the maximum-margin problem of the narrow network to such points of the wide one (Theorems 4.5 and 4.8).

## Limits

- The wide network starts at a special point, where the copies of a unit are proportional to one another. The theorem says nothing about a wide network with a generic start.
- The proof takes the same generalized gradient for all copies of a unit, and assumes that the solution of the gradient flow is unique. For ReLU units the second is an extra condition, because the flow can have several solutions where an input of a unit is zero.
- The theorem is for gradient flow. Gradient descent and SGD with the same batches are tested in experiments.
- What is said here was read in version 3 on arXiv, of October 2025: Sections 1 and 3 to 5, and the proofs for neuron splitting in Appendices A to C.

> [!notation]
> - $c_i$ — the factor of copy $i$ of the split unit.
> - $T$ — the linear map from the parameters of the narrow network to those of the wide one.
> - $\vartheta$ — the parameters of the wide network; the paper writes `η`.
