---
type: paper
title: "Neural Networks Fail to Learn Periodic Functions and How to Fix It"
authors: [Liu Ziyin, Tilman Hartwig, Masahito Ueda]
year: 2020
venue: "Advances in Neural Information Processing Systems 33 (NeurIPS 2020)"
arxiv: "2006.08195"
summary: Proves that ReLU and tanh networks become linear and constant along every ray, so neither extrapolates a periodic function, and proposes Snake, which approximates any piecewise continuously differentiable periodic function.
review: draft
---

## What it shows

- Proves that a feedforward ReLU network of any fixed depth and widths converges to a linear transformation along every ray from the origin, and that the transformation depends only on the direction of the ray (Theorem 1).
- Proves the corresponding statement for a tanh network: along every ray it converges to a constant vector that depends only on the direction (Theorem 2).
- Argues that the same conclusion holds for any continuous activation that tends asymptotically to ReLU or to tanh, such as Swish and Leaky ReLU (Section 2.2).
- Reports an experiment with one hidden layer of 512 units trained on samples of $x$, $\tanh(x)$, $\sin(x)$ and $x^2$ on $[-5,5]$ with a gap in $[-1,1]$: the ReLU network diverges to $\pm\infty$ and the tanh network levels off towards a constant, neither reproducing the target (Section 2.1 and Figure 1).
- Proposes the activation $x+\sin^2(x)$, called Snake, and proves that a one-hidden-layer Snake network of growing width converges to any piecewise continuously differentiable periodic function pointwise, and uniformly when the function is continuous (Theorem 3).

## Limits

- Theorems 1 and 2 are asymptotic statements about the function a network computes as the input grows along a ray; they say nothing about how close the network is to the target on the training region, and hold for untrained as well as trained networks.
- The experiment uses one architecture, one hidden layer of 512 units, and one-dimensional inputs; the paper reports no error bars beyond the median and the 90 percent interval over 21 runs.
- Theorem 3 is an approximation statement for the proposed activation, not a statement about training.
