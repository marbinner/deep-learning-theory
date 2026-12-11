---
type: paper
title: "SCAFFOLD: Stochastic Controlled Averaging for Federated Learning"
authors: ["Sai Praneeth Karimireddy", "Satyen Kale", "Mehryar Mohri", "Sashank J. Reddi", "Sebastian U. Stich", "Ananda Theertha Suresh"]
year: 2020
venue: "Proceedings of the 37th International Conference on Machine Learning (ICML), PMLR 119:5132-5143"
arxiv: "1910.06378"
summary: Analyses federated averaging, attributes its slowdown on non-IID data to client drift, and proposes SCAFFOLD with control variates, which converges for arbitrarily dissimilar clients.
review: draft
---

## What it shows

- Formalizes federated optimization as minimizing the average of client losses with stochastic gradients, and defines bounded gradient dissimilarity between clients and bounded Hessian dissimilarity (Section 2, assumptions (A1) and (A2)).
- Gives a convergence rate for federated averaging in which the leading terms grow with the gradient dissimilarity, and proves a lower bound showing that the dependence on dissimilarity cannot be removed from its rate, which the paper calls nearly optimal up to a dependence on the strong convexity constant (Section 3, Theorems I and II).
- Describes client drift: with different local optima, the local updates move towards each client's own optimum, so the server update moves towards the average of the local optima rather than to the global one (Section 3.2 and Figure 1).
- Introduces SCAFFOLD, which adds to each local gradient the difference between a server control variate and the client's control variate, and which reduces to federated averaging when the control variates are zero (Section 4, Algorithm 1).
- Proves that SCAFFOLD converges for arbitrarily dissimilar clients, with a rate that matches SGD with a batch `K` times larger when all clients participate (Section 5, Theorem III).
- Proves for quadratic objectives that the number of local steps SCAFFOLD can use profitably is set by the dissimilarity of the Hessians, not of the gradients (Section 6, Theorem IV).
- Reports simulated quadratics and experiments on EMNIST in which federated averaging slows down as the number of local steps grows on dissimilar clients, while SCAFFOLD does not (Section 7).

## Limits

- The convergence rate that does not depend on dissimilarity is proved under smoothness and bounded gradient variance, with strong convexity, convexity or neither, but not for the non-convex objectives of deep networks without those assumptions (Theorem III).
- The analysis of the gain from local steps, in terms of Hessian dissimilarity, is for quadratic objectives only; the paper calls the general case a challenging open problem (Section 6).
- The experiments are on logistic regression and a two-layer network on EMNIST, and on simulated quadratics, not on large deep networks.
