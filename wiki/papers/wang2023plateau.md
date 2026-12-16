---
type: paper
title: "Plateau in Monotonic Linear Interpolation -- A \"Biased\" View of Loss Landscape for Deep Networks"
authors: [Xiang Wang, Annie N. Wang, Mo Zhou, Rong Ge]
year: 2023
venue: "International Conference on Learning Representations (ICLR) 2023"
arxiv: "2210.01019"
summary: Shows that a long plateau in loss and error along the interpolation from initialization to training is caused by bias terms, small initialization and depth, and that it need not reflect optimization difficulty.
review: draft
---

> [!notation]
> - $\alpha$ — the coefficient of the linear interpolation between initialization and trained parameters.
> - $r$ — the depth of the network in the source's notation.
> - $\Delta_{\min}$ — the gap between the largest and second-largest trained last-layer biases.
> - $V_{\max}$ — the bound on the norm of the trained layer weights in Theorem 1.

## What it shows

- Proves that in a deep fully connected network with an output bias, a small weight initialization and a gap between the largest last-layer bias and the others, the error stays at its random-guessing value $1-1/k$ over an interval of the interpolation and the loss stays near $\log k$; it observes that, since empirically $\Delta_{\min}/(2V_{\max}^r)$ is smaller than $1$ and does not change much with depth, the plateau is longer for greater depth (Theorem 1 and Assumption 1, Section 3).
- Proves for an $r$-homogeneous-weight network $f_i(x) = \langle W_{i,:}, x\rangle^r + b_i$ on a balanced orthogonal-feature dataset that gradient flow from a small initialization reaches zero error with a bias gap (Theorem 2 and Proposition 1, Section 4), and that the error and loss interpolation curves have a plateau and are eventually non-increasing or decreasing in $\alpha$ (Theorem 3, Section 4.1).
- Reports experiments on fully connected networks on MNIST and Fashion-MNIST and VGG networks on CIFAR-10 and CIFAR-100: removing biases shortens the error plateau, homogeneous interpolation of the biases shortens the error plateau for networks with all or last-layer biases relative to linear interpolation, and smaller initialization or greater depth lengthens the plateau (Section 5).
- Reports on balanced MNIST classification that the class learned last tends to have the largest output bias (Section 5).

## Limits

The plateau explanation requires the bias gap for the error plateau and a small initialization for the stated bounds; the paper says the theory does not imply anything about the hardness of optimization, and that it observes plateaus with standard initialization on CIFAR-100 without a proof there (Section 1.1 and Section 6). The bias dynamics are analyzed for a two-layer $r$-homogeneous-weight model with orthogonal class means, not for general architectures or correlated features.
