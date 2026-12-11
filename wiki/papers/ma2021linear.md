---
type: paper
authors: [Chao Ma, Lexing Ying]
title: "On Linear Stability of SGD and Input-Smoothness of Neural Networks"
year: 2021
venue: "Advances in Neural Information Processing Systems 34 (NeurIPS 2021)"
arxiv: "2105.13462"
summary: Defines linear stability of a minimum for stochastic gradient descent at every moment order, gives an exact condition, bounds the per-example gradient moments at a stable minimum, and links flat minima to input smoothness.
review: draft
---

## What it shows

- Defines the $k$-th order linear stability of a minimum for SGD with learning rate and batch size, through the $k$-th moment of the linearized dynamics, and proves that it holds if and only if a linear operator built from the batches does not increase the Frobenius norm on a cone of symmetric tensors of order $k$: all symmetric tensors when $k$ is odd, and the positive semidefinite ones when $k$ is even (Definition 5, Theorem 1).
- If a global minimum is $k$-th order linearly stable, then the $2k$-th moment of each coordinate of the gradient of the model output at a training example is bounded by a quantity that grows with the batch size and decreases with the learning rate (Theorem 2). For $k=1$ the bound controls the sum of the squared gradients at the training data, which is the trace of the Hessian at an interpolation solution.
- For a network whose first layer multiplies its parameters by the input, the gradient of the model with respect to the input is bounded by the gradient with respect to those parameters, so flatness at an interpolation solution bounds the gradient of the model in its input (Section 1, Equation 4).
- Combining the two gives bounds on Sobolev seminorms of the model function at the training data; with a covering condition on the data and a local smoothness condition this bounds the generalization error, and with the local smoothness condition alone it bounds the change of the model near the training data, which is the adversarial robustness bound (Section 5).
- Reports experiments on a fully connected network trained on FashionMNIST and a VGG-11 trained on CIFAR10, in which the gradient norm with respect to the parameters and with respect to the inputs are correlated, and both are smaller for a larger learning rate and a smaller batch size (Section 1, Figure 1).

## Limits

- The linear stability analysis is of the linearized dynamics around an interpolation solution, not of the trajectory of SGD itself; the paper says that linear stability characterizes the local behavior of the iterates and that the real iterates may oscillate at a distance from the minimum where the quadratic approximation fails (Section 3).
- The moment bounds are necessary conditions for stability, not sufficient ones, and the exact condition of Theorem 1 is implicit in a linear operator over tensors (Section 3).
- The generalization bound assumes a local smoothness condition on the model around the minimum and a condition under which the training inputs cover the data distribution; the robustness bound assumes only the local smoothness condition. The experiments measure the two gradient norms but do not test the generalization bound (Section 5).
- The paper analyses interpolating minima of the squared loss, and does not treat minima at which the per-example gradients do not vanish.