---
type: paper
title: "Federated Optimization in Heterogeneous Networks"
authors: [Tian Li, Anit Kumar Sahu, Manzil Zaheer, Maziar Sanjabi, Ameet Talwalkar, Virginia Smith]
year: 2020
venue: "Machine Learning and Systems (MLSys) 2020"
arxiv: "1812.06127"
summary: Proposes FedProx, which adds a proximal term to the local objective, proves non-convex convergence under a bounded local dissimilarity, and reports that it stabilizes federated averaging on heterogeneous data.
review: draft
---

## What it shows

- Formalizes federated optimization as the minimization of a weighted average of local objectives with possibly non-convex local functions, and introduces FedProx, in which each selected device approximately minimizes its local objective plus a proximal term that keeps its model near the shared one (Section 3, Algorithm 2).
- Defines $B$-local dissimilarity: the quantity the source writes as `B(w)`, the square root of the ratio of the mean squared norm of the local gradients to that of the global one, and assumes that for some $\varepsilon>0$ it is bounded by a constant the source writes as `B_\epsilon` at every point where the squared gradient norm of $f$ exceeds $\varepsilon$ (Section 4.1, Definition 3 and Assumption 1).

> [!notation]
> - $\varepsilon$ — a threshold on the squared gradient norm of $f$: the assumption bounds the dissimilarity only at the points where the squared gradient norm of $f$ exceeds it.
- Proves that one round of FedProx decreases the global objective by a stated amount when the proximal coefficient, the number of devices and the inexactness of the local solves satisfy an explicit condition, for non-convex local objectives (Section 4.2, Theorem 4 and Remark 5, whose conditions are that the product of the inexactness and the dissimilarity is below one, and that the dissimilarity over the square root of the number of active devices is below one), and a convergence rate to approximate stationary points (Theorem 6).
- Proves that in the convex case with exact local solves, when the dissimilarity is large and at most half the square root of the number of active devices, the proximal coefficient that makes the condition hold is about six times the smoothness times the square of the dissimilarity (Corollary 7).
- Reports that on four synthetic datasets whose statistical heterogeneity increases, federated averaging (FedProx with zero proximal coefficient) converges more slowly as the data become more heterogeneous at a fixed number of local epochs, and that a positive proximal coefficient stabilizes runs that diverge (Section 5.3, Figures 1 and 2).

## Limits

The convergence guarantee is for the FedProx framework with a positive proximal coefficient and local solves of stated inexactness; the paper states that its analysis does not show FedProx to be better than distributed SGD, only to converge under sufficient conditions (Section 4.2, Remark 8). The dissimilarity assumption bounds the local gradients relative to the global one on the set where the gradient of $f$ is larger than $\varepsilon$; the paper measures a proxy of it — the variance of the gradients on each device — on the synthetic and on the real datasets (Section 5.3.3, Appendix C.3.2). The experiments are on multinomial logistic regression (MNIST on 1,000 devices, FEMNIST on 200), two LSTM tasks (Sent140 on 772 devices, Shakespeare on 143) and synthetic data of 30 devices, and the number of local epochs is fixed rather than tuned per dataset (Section 5.1).