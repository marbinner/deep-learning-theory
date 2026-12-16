---
type: assumption
summary: The features of a modern Hopfield network follow a continuous-time gradient flow whose update is a softmax-weighted combination of the stored patterns minus the state.
axis: algorithm
models: ["[[Hopfield network]]"]
source: "[[schimmenti2026bifurcation]]"
locator: "Section I, Eq. (1)"
review: draft
---

The state of a modern Hopfield network evolves in **continuous time**. With $P$ stored patterns $\xi_\mu \in \mathbb{R}^N$ collected as the rows of the $P \times N$ matrix $\Xi$, the state $z(t) \in \mathbb{R}^N$ follows

$$\dot z = \Xi^\top \operatorname{softmax}(\beta \Xi z) - z,$$

so that the update is a softmax-weighted combination of the stored patterns minus the current state, at inverse temperature $\beta$.

> [!notation]
> - $N$ — the dimension of the feature space of the state and the patterns.
> - $P$ — the number of stored patterns.
> - $\Xi$ — the $P \times N$ matrix whose rows are the stored patterns.
> - $\mu$ — an index over the stored patterns.
> - $\xi$ — a stored pattern: $\xi_\mu$ is pattern $\mu$, a vector in $\mathbb{R}^N$.
> - $z$ — the state of the network: $z(t)$ is a vector in $\mathbb{R}^N$ at time $t$.
> - $\beta$ — the inverse temperature of the softmax.
> - $\operatorname{softmax}$ — the softmax of a vector of scores: it exponentiates each entry and divides by the sum of the entries; the source writes it `softmax`.

```quote
Here, we consider the pattern retrieval dynamics given by a modern Hopfield network (MHN) in an $N$-dimensional feature space of vectors $\mathbf{x}=(x_{1},x_{2}...,x_{N})^{T}$. We introduce a matrix $\bm{\Xi}$, which is a $K\times N$ matrix whose components $\Xi_{\mu i}$ indicate the $i$-th feature value of pattern $\mu$. In the following, we will denote each pattern as a vector with $\bm{\xi}_{\mu}$. The dynamics of features follow the equation:

$$\dot{\bm{x}}=\bm{\Xi}^{\intercal}\operatorname{softmax}(\beta\bm{\Xi}\bm{x})-\bm{x}\,$$

(1)
```

## Remarks

- The source writes the state as `x`, the number of stored patterns as `K`, and each stored pattern as `\xi_\mu`; here the state is $z$, the number of stored patterns is $P$, and the stored pattern is $\xi_\mu$.
- The source also considers the Euclidean version of the dynamics with an energetic bias (Eqs. (2) and (3) of the source); its fixed points and convex-dual formulation are the subject of the results that assume this condition.
- The fixed points of this continuous-time dynamics are the fixed points of the modern Hopfield update of [[Modern Hopfield update]], $z = \Xi^\top \operatorname{softmax}(\beta \Xi z)$.
