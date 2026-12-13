---
type: paper
title: "Exponential Convergence Time of Gradient Descent for One-Dimensional Deep Linear Neural Networks"
authors: [Ohad Shamir]
year: 2019
venue: "Conference on Learning Theory (COLT) 2019, PMLR 99:2691-2713"
arxiv: "1809.08587"
summary: Proves that gradient descent on a one-dimensional deep linear network can need exponentially many iterations in the depth, with standard random initializations, and shows empirically that the same scaling can occur with matrix layers.
review: draft
---

## What it shows

- For a depth-$k$ linear network with scalar parameters, minimizing $f(\prod_{i=1}^{k} w_i)$ by gradient descent, the number of iterations to reach a fixed suboptimality is at least $\exp(\Omega(k))$ with probability at least $1 - \exp(-\Omega(k))$ over an i.i.d. zero-mean unit-variance initialization that satisfies the two conditions of Assumption 2 of the source (the probability of the interval `[-a, a]` at most `c_1 a` for every `a ≥ 0`, and the mean absolute value at most `1 - c_2`), for every step size up to $\exp(ck)$, under mild conditions on the loss (Theorem 1).
- The same lower bound holds from a deterministic near-identity initialization, with every step size $\eta \le c$ for some positive constant $c$ independent of the depth (Theorem 2).
- The bound is nearly tight: for the squared-error objective and the paper's conditions on the target and the initialization, gradient descent reaches accuracy within $\varepsilon$ in at most $\exp(\tilde{O}(k)) \cdot \max\{1, \log(1/\varepsilon)\}$ iterations, with step size $\eta = k^{-c}$ for some large enough constant $c$ (Theorem 3).
- Experiments with $25 \times 25$ matrix layers and a target of $-I$ suggest the exponential scaling also occurs in higher dimensions under Xavier initialization and under near-identity initialization with the smaller variance $1/(dk)^{2}$, but not under near-identity initialization with the larger variance $1/(dk)$, which the paper notes is, up to numerical constants, the largest variance that keeps the second moment of the product of the layers bounded independently of $d$ and $k$ (Section 4, Figure 2).

> [!notation]
> - $c$ — a positive constant of the source's theorems, independent of the depth.
> - $\varepsilon$ — the accuracy of the positive result of the source (Theorem 3): the suboptimality that the bound of Theorem 3 reaches.

## Limits

The theorems are for one-dimensional layers, the scalar product $\prod_i w_i$ of Equation 2 of the paper, and the gradient descent the paper analyses, whose step uses the full gradient of the objective; the higher-dimensional case is empirical only. The conditions on the loss in Assumption 1 of the paper require the loss to increase on an interval starting at $-\frac{1}{2}$ and to take values above its infimum on the prediction range, which the paper calls a non-symmetry with respect to positive and negative values and says is arbitrary, similar results holding with the roles reversed (Section 3). The paper itself states that its results do not imply that gradient-based methods cannot learn deep linear networks in general, only that plain gradient descent with standard initializations can be intractable at large depth.