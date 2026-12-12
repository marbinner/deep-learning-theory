---
type: paper
title: "Continuously Differentiable Exponential Linear Units"
authors: ["Jonathan T. Barron"]
year: 2017
venue: "arXiv preprint"
arxiv: "1704.07483"
summary: "Reparametrizes the exponential linear unit so that it is continuously differentiable at zero for every value of its shape parameter, and studies the derivative, scale similarity and limits of the resulting activation."
review: draft
---

## What it shows

- Defines the continuously differentiable exponential linear unit (CELU) as the exponential linear unit whose negative branch is alpha times (exp(x/alpha) - 1), so that the derivative at zero is 1 for every alpha (Equation (3)).
- Gives the derivatives with respect to the input and to alpha (Equation (5) and the display that follows it), and notes that they can be computed by precomputing exp(x/alpha) (the paragraph before Equation (6)).
- Shows that CELU is scale-similar, CELU(x, alpha) = CELU(cx, c alpha)/c (Equation (6)), and that it tends to the rectifier as alpha tends to zero from the right and to the identity as alpha tends to infinity (Equations (7) and (8)).
- Observes that ELU and CELU agree when alpha is 1 (Equation (4)), and that the derivative of ELU is discontinuous at zero when alpha is not 1 while that of CELU is bounded (Equations (2) and (5)).

## Limits

The paper is a short note: it defines the activation and its derivatives and states its limits and scale similarity, but reports no experiments, no training results and no analysis of the activation in a network. The bounded derivative is stated in the abstract and shown by Equation (5); the paper does not discuss smoothness beyond first-order continuous differentiability, monotonicity, or whether the function is bounded.
