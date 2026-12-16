---
type: paper
title: "The Power of Random Features and the Limits of Distribution-Free Gradient Descent"
authors: [Ari Karchmer, Eran Malach]
year: 2025
venue: "Proceedings of the 42nd International Conference on Machine Learning (ICML 2025)"
arxiv: "2505.10423"
doi: 10.48550/arXiv.2505.10423
summary: Shows that distribution-free learnability by finite-precision mini-batch SGD implies approximation by polynomially many random features, through statistical query dimension.
review: draft
---

## What it shows

- Defines probabilistic dimension complexity and an average-case variant over a prior on target concepts, the average probabilistic dimension complexity $\mathrm{adc}_{\varepsilon,\delta}(\mu)$ (Definitions 3.1 and 3.2).
- States the main theorem: if a $\mathsf{bSGD}(T,\rho,B,p)$ method learns every source distribution of a target class to squared-loss error at most $1/10$, and $B\rho^2 \ge \Omega(\log(Tp/\delta))$, then there exists a distribution over embeddings into a dimension polynomial in $Tp/\rho^2$ such that, with probability at least $1-\delta$ over the target drawn from the prior, every input distribution is approximated to 0-1 error $\varepsilon$ by a linear combination of the features (Theorem 3.3; equivalently $\mathrm{adc}_{\varepsilon,\delta}(\mu)$ is polynomial in $Tp/\rho^2$).
- Reduces this to a polynomial bound on $\mathrm{adc}_{\varepsilon,\delta}(\mu)$ in the statistical query dimension of the concept class (Theorem 4.1), using the conversion of $\mathsf{bSGD}$ to SQ of Abbe et al. (Theorem 3.4, citing their Theorem 1c) and the query lower bound in terms of SQ dimension (Theorem 3.6, citing Blum et al.).
- Proves an infinite separation between average probabilistic dimension complexity and standard dimension complexity (Corollary 3.7).

> [!notation]
> - $\mathsf{bSGD}$ — finite-precision mini-batch stochastic gradient descent on a differentiable model.
> - $\rho$ — the grid spacing of the rounded gradient: the gradient precision.
> - $T$ — the number of gradient steps.
> - $\mu$ — a prior distribution over the target concepts.
> - $\mathrm{adc}_{\varepsilon,\delta}(\mu)$ — the average probabilistic dimension complexity of a hypothesis class with prior $\mu$, at error $\varepsilon$ and failure probability $\delta$.
> - $\delta$ — the failure probability of the random-feature guarantee.
> - $\varepsilon$ — the approximation error of the random-feature guarantee.

## Limits

- The result is distribution-free over data distributions and concerns mini-batch SGD with fresh batches; it does not state an analogue for full-batch gradient descent or for mini-batches drawn from one fixed training set.
- The random-feature guarantee is existential (a distribution over embeddings), not a training algorithm that finds the coefficients efficiently.
- The paper notes after Theorem 3.3 that the restriction on gradient precision is necessary: for fine precision $\rho < 1/(8B)$, Abbe et al.'s Theorem 1a lets SGD learn parities, which would contradict the SQ dimension bound for parities.
