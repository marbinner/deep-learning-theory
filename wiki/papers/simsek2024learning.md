---
type: paper
title: "Learning Gaussian Multi-Index Models with Gradient Flow: Time Complexity and Directional Convergence"
authors: [Berfin Şimşek, Amire Bendjeddou, Daniel Hsu]
year: 2025
venue: "International Conference on Artificial Intelligence and Statistics (AISTATS) 2025, PMLR 258:4204-4212"
arxiv: "2411.08798"
summary: "Under the correlation loss a neuron on the sphere needs a time of exact order d to the power p/2 - 1 to find the hidden directions of a Gaussian target with information exponent p of at least three, and of order log d for p = 2."
review: draft
---

## What it shows

The target is a sum of one function of $k$ hidden directions, on standard Gaussian inputs. The network is a sum of neurons with a fixed activation, unit weight vectors and fixed second-layer weights. It is trained by gradient flow on the sphere with the [[correlation loss]] on the population, so the neurons do not interact.

- **Theorem 2.1**: let the correlations of a neuron with the hidden directions start positive and of order $d^{-1/2}$. For an information exponent $\kappa\ge3$, a time of order $d^{\kappa/2-1}$ is necessary and sufficient for the projection on the hidden subspace to reach constant size. For $\kappa=2$ the time is of order $\log d$. The hidden directions may have non-negative dot products with each other.
- **Remark 2.1** credits the order for one hidden direction to [[benarous2021online|Ben Arous et al. (2021)]], and the lower bound for orthogonal directions to later work of Ben Arous et al.
- **Proposition 2.2**: when the hidden directions are orthonormal, a neuron converges to the one that is nearest at the start. About $k\log k$ neurons then find all of them with high probability (Section 2.3).
- **Theorem 3.2**: when the target is one Hermite polynomial of degree $\kappa$ and every two of the directions have the same dot product, the average direction turns from a saddle into a local minimum once the dot product passes $(\kappa-2)/(k+\kappa-2)$.

## Limits

- The loss is the correlation loss, not the squared error. The second layer is fixed, and the activation has non-negative products of Hermite coefficients with the target (Assumption 1.2).
- The input covariance is the identity, and the flow is that of the population loss. The paper gives no sample size.
- The theorem takes positive correlations at the start as an assumption.

> [!notation]
> - $\kappa$ — the information exponent of the target.
