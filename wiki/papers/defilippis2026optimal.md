---
type: paper
title: "Optimal scaling laws in learning hierarchical multi-index models"
authors: [Leonardo Defilippis, Florent Krzakala, Bruno Loureiro, Antoine Maillard]
year: 2026
venue: "arXiv preprint"
arxiv: "2602.05846"
doi:
summary: "For a target that is a sum of many ridge functions with power-law weights, gives the optimal error of recovering its directions as power laws in the sample size, and a spectral method and a two-layer network that reach them."
review: draft
---

## What it shows

The inputs are isotropic Gaussian. The target is a noisy sum of even functions of $P$ orthogonal directions, and the weight of the $k$-th direction falls as $k^{-\gamma}$. The sample size $n$ is proportional to the dimension $d$.

> [!notation]
> - $P$ — the number of directions of the target.
> - $\gamma$ — the exponent with which the weights of the directions fall.

- **Theorem 3.2**: the smallest possible error of recovering the directions, weighted by their importance, falls as $(n/d)^{-1+1/(2\gamma)}$ and then as $P d/n$, with a list of the sample sizes at which the single directions appear ([[The optimal recovery error of a scale-free target falls as a power of the sample size and then as one over it]]).
- **Theorem 3.6**: a spectral estimator that reads the directions from the isolated eigenvalues of one matrix reaches the same rates ([[A spectral estimator attains the optimal recovery rate of a scale-free target]]).
- **Theorem 3.9**: a two-layer network with this estimator as its first layer and a ridge-regularized second layer has an excess risk of the same order ([[A two-layer network with a spectral first layer and a ridge readout predicts at the optimal recovery rate]]).
- **Theorem 3.13**: for link functions with a zero second Hermite coefficient, approximate message passing has a smaller exponent. The paper expects that the gap to the optimum is a computational one.

## Limits

- No network is trained by gradient descent, and no statement contains a training time. The paper names SGD as an open direction (Section 4).
- The number of directions stays fixed while the dimension grows, and is made large afterwards.
- The inputs are isotropic. The only power law is in the weights of the target.
- The optimal error is that of the directions. The smallest possible prediction error is not derived (Remark 3.10).
