---
type: paper
title: "On the diffusion approximation of nonconvex stochastic gradient descent"
authors: [Wenqing Hu, Chris Junchi Li, Lei Li, Jian-Guo Liu]
year: 2019
venue: "Annals of Mathematical Sciences and Applications 4(1), 3-32 (2019)"
arxiv: "1705.07562"
summary: Proves a second-order weak diffusion approximation of nonconvex SGD on finite time intervals and analyzes the exit times of the approximating diffusion from local minimizers and saddle points.
review: draft
---

## What it shows

- Under uniform smoothness of the per-example losses, a second-order stochastic modified equation with state-dependent gradient noise covariance is a weak order-two approximation of nonconvex SGD on any fixed time interval (Theorem 1, Section 3).
- For the approximating diffusion with drift minus the gradient of the objective and uniformly positive-definite noise matrix, the expected hitting time of the boundary of a small convex set around a nondegenerate local minimum satisfies an asymptotic exponential law in the inverse learning rate, with the mean number of iterations exponential in one over the learning rate (Theorem 2 and Remark 1, Section 4.1).
- For a nondegenerate saddle point, the expected hitting time of the diffusion is of order $\log(1/\eta)$ in the inverse learning rate (Theorem 3, Section 4.2).
- The paper discusses how the batch size enters the diffusion covariance and argues that smaller batches increase the noise and speed escape from sharp minima and saddle points (Section 5).

## Limits

- The diffusion approximation is proved only on a fixed finite time interval; in the introduction the paper warns that its result is not a proof of the $O(\eta^{-1}\log\eta^{-1})$ escaping rate because the approximation is proved only on a fixed finite interval, while on $[0,\infty)$ it is valid only in a weaker topology (Section 1).
- The exit-time theorems are about the continuous-time diffusion process, not about the discrete SGD iterates, and require the noise matrix to be uniformly positive definite (Section 4.1, Theorem 2, and Section 4.2, Theorem 3).
- The numerical experiments illustrate the batch-size discussion rather than testing the exit-time asymptotics for discrete SGD (Section 6).
