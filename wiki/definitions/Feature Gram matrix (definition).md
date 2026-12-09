---
type: definition
kind: object
summary: The Gram matrix of the features a network computes on a set of inputs, with the cosine kernel between pairs of them.
axis: architecture
source: "[[huh2023low]]"
locator: "Section 2.3"
review: draft
---

Let a network with parameters $\theta$ compute, for each input $x_i$ of a set of $N_{\mathrm{set}}$ inputs, a feature vector $\psi_i \in \mathbb{R}^{m}$ taken before the last layer. The **feature Gram matrix** of the network on the set is

$$G_{ij} = \frac{\psi_i^\top \psi_j}{\lVert \psi_i \rVert \, \lVert \psi_j \rVert} ,$$

the cosine kernel between the features of $x_i$ and of $x_j$. Its size $N_{\mathrm{set}}$ is the size of the input set, and does not depend on the parameters.

```quote
We analyze the embedding space by computing the effective rank on the Gram/kernel matrix $K\in\mathbb{R}^{p\times p}$ where $p$ is the size of the test set. The $ij$-th entry of the Gram matrix corresponds to a distance kernel $K_{ij}=\kappa(\phi_{i},\phi_{j})$ where $\phi_{i}$ corresponds to the $i$-th column of $\Phi$.
```

> [!notation]
> - $\psi_i$ — the feature vector the network computes on the input $x_i$, before the last layer.
> - $G$ — the feature Gram matrix, with entries $G_{ij}$ between the features of $x_i$ and $x_j$.
> - $N_{\mathrm{set}}$ — the number of inputs the Gram matrix is computed on: its size.

## Remarks

- The source computes the Gram matrix on the test set, with $256$ random inputs for the measurements at initialization, and compares networks at zero training error when they are non-linear, so that the comparison is not confounded by the extra expressivity of depth ([[huh2023low]], Section 2.3).
- The source also reports that linear and correlation kernels give the same observations (Appendix D of [[huh2023low]]).
- For a linear network the rank of the Gram matrix of its outputs is tied to the rank of its effective weight matrix: the source reports an almost one-to-one relationship between the two effective ranks (Appendix L of [[huh2023low]]).
- The source writes the Gram matrix as `K` and the feature vector as `\phi_i`; this wiki reserves $K$ for a kernel, so this note writes the Gram matrix $G$ and the feature vector $\psi_i$.
