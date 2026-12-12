---
type: paper
title: "Quadratic models for understanding catapult dynamics of neural networks"
authors: [Libin Zhu, Chaoyue Liu, Adityanarayanan Radhakrishnan, Mikhail Belkin]
year: 2024
venue: "ICLR 2024"
arxiv: "2205.11787"
summary: Proves the catapult phase for the neural quadratic model of a two-layer ReLU network, on one training example and on several one-dimensional ones, and reports that it tracks the network's generalization above the critical learning rate.
review: draft
---

## What it shows

> [!notation]
> - $\varepsilon$ — the width-dependent margin $\varepsilon = \Theta(\log m/\sqrt m)$ that keeps the learning rate away from the two ends of the catapult band.

- The neural quadratic model (NQM) of a two-layer fully connected ReLU network, the second-order Taylor expansion of the network's output around its initialization, trained with the squared loss by full-batch gradient descent, has three learning-rate phases as the linear network does: monotone convergence below $\eta_{\mathrm{crit}} = 2/\lambda_{\max}(H_{\mathcal L}(w_0))$, the critical learning rate of Definition 2, a catapult phase between it and $\eta_{\max} = 4/\lambda_0$, and divergence above.
- On one training example with a super-critical learning rate in $[(2+\varepsilon)/\lambda_0,(4-\varepsilon)/\lambda_0]$, where $\varepsilon=\Theta(\log m/\sqrt m)$ vanishes with the width, the loss rises with high probability to the order $\Omega\!\left(m(\eta\lambda_0-2)^2/\log m\right)$ and then falls to $O(1)$, while the tangent kernel falls; after the fall the dynamics are linear again, and the stable equilibria have $\lambda\in[\varepsilon,2/\eta-\varepsilon]$.
- With several one-dimensional training examples the catapult occurs in the top eigendirection of the tangent kernel: for $\eta\in[(2+\varepsilon)/\lambda_1(0),(2-\varepsilon)/\lambda_2(0)]$ only the top component spikes, and for $\eta\in[(2+\varepsilon)/\lambda_2(0),(4-\varepsilon)/\lambda_1(0)]$ both of the two analysed components do.
- The two-layer linear network of [[lewkowycz2020large]] is the special case of the general quadratic model with zero linear feature term, so the NQM analysis contains the earlier solvable model.
- Above the critical learning rate the best test loss of the network and of the NQM is smaller than at any sub-critical learning rate and decreases with the learning rate over a range beyond the critical one, across fully connected and convolutional networks with ReLU, Tanh and Swish activations on five datasets; the linearized model is worse than both. Below the critical learning rate the three models have nearly identical test loss.

## Limits

- The theorems are for the NQM, an approximation of a two-layer ReLU network that is exact at the initialization and in the width, not for the network itself; the paper's evidence that the network behaves alike is empirical (Section 3.3, Appendix N).
- The multi-example theorem assumes the input dimension is one (Assumption 1) and analyses the dynamics projected on two eigendirections of the tangent kernel; the general case of the paper's own analysis is left open.
- The width condition is $m\gg\max\{d,n\}$ and the inputs and labels are $O(1)$; $\varepsilon$ in the learning-rate range vanishes with the width, so the band's edges are not resolved at finite width.
- The generalization comparison reports the best test loss during training at each learning rate, for one initialization; the paper does not study momentum or learning-rate schedules, and its theory is for full-batch gradient descent.