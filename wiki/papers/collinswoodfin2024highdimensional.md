---
type: paper
title: "High-dimensional limit of one-pass SGD on least squares"
authors: [Elizabeth Collins-Woodfin, Elliot Paquette]
year: 2024
venue: "Electronic Communications in Probability 29, 1-15"
arxiv: "2304.06847"
doi: "10.1214/23-ECP571"
summary: "Proves that one-pass SGD on least squares follows a diffusion with an explicit error in high dimension, for inputs that satisfy a concentration inequality for quadratic forms."
review: draft
---

## What it shows

- One-pass SGD with one fresh example in each step on the squared error of a linear model, with a penalty. The learning rate is of the order of one over the dimension.
- Assumption 1.3 on the inputs: projections on fixed vectors are sub-Gaussian up to a small power of the dimension, and quadratic forms concentrate as in the Hanson-Wright inequality. Independent coordinates are not needed.
- Theorem 1.5: the value of every quadratic function along SGD is close to its value along a diffusion, with an error of the order $d^{-1/2+9\varepsilon}$ times an exponential of the number of steps over the dimension. This is for up to a constant times $d\log d$ steps.
- The mean risk of the diffusion solves a Volterra integral equation.

> [!notation]
> - $\varepsilon$ — a small positive number.

## Limits

- The model is linear and the loss is the squared error.
- The condition on quadratic forms forces the length of the input to be nearly constant.
