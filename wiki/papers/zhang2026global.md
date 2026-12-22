---
type: paper
title: "Global Exponential Convergence of Two-Layer Linear Network Training"
authors: [Stephen Y Zhang, Gabriel Peyré]
year: 2026
venue: "arXiv preprint"
arxiv: "2610.09356"
summary: Shows that training a two-layer linear network closes on the covariance of its neuron weights at every width, and uses the spectrum that this flow conserves to prove linear convergence for all time.
review: draft
---

## What it shows

- Gradient flow on a two-layer linear network moves the uncentered covariance of the neuron weights by an equation of its own, at every width and for every differentiable loss of the predictor, and it conserves the spectrum of that covariance multiplied by a signature matrix (Proposition 2.1).
- A gap in that spectrum bounds the covariances of the input weights and of the output weights from below for all time (Definition 2.2 and Proposition 2.3).
- For a smooth loss with a Polyak–Łojasiewicz inequality and a positive initial gap, gradient flow exists for all time and the loss gap falls exponentially, at a rate that is a product of the gap and of the constant of the inequality (Theorem 3.1). A random initialization of large enough width keeps most of the gap (Corollary 3.4).
- Full-batch gradient descent closes on the same covariance at every step size, with one further term of second order in the step (Eq. (9)), and converges at a linear rate below an explicit step size (Theorem 3.6).
- Heavy-ball momentum does not close on the covariance of the weights. It closes on the joint covariance of weights and velocities (Eq. (14)), and it converges at a linear rate under a condition on the initial energy and the damping (Theorem 5.2).
- On one special level of the conserved spectrum, the predictor obeys an equation of its own (Proposition E.2). In general the conserved spectrum and the predictor do not determine how the predictor moves (Remark E.3).

## Limits

The networks are linear. The convergence results for deep linear residual networks (Theorems 4.1 and 4.2) assume a bound on the residual paths. For ReLU networks the paper derives the conserved difference of norms and says that homogeneity does not give the same closure on a covariance (Appendix D.4). Stochastic gradients are not treated. The authors state that they used generative AI tools and reviewed the result.
