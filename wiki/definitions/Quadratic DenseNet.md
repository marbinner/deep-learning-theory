---
type: definition
kind: object
axis: architecture
summary: A densely connected network with quadratic activation, whose output is a weighted sum of the outputs of all its layers.
source: "[[allen2020backward]]"
locator: "Section 1.1, Eq. (1.2)"
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

A **quadratic DenseNet** of depth $L$ is the network

$$G(x) = \sum_{\ell=2}^{L} \langle \upsilon_\ell, G_\ell(x) \rangle, \qquad G_0(x) = x, \qquad G_1(x) = \varphi(x) - \mathbb{E}[\varphi(x)], \qquad G_\ell(x) = \varphi\Bigl(\sum_{j \in \mathcal{J}_\ell} M_{\ell,j} G_j(x)\Bigr),$$

where the activation $\varphi$ is the square, $M_{\ell,j}$ are weight matrices and $\upsilon_\ell$ are readout vectors. The index set $\mathcal{J}_\ell \subseteq \{0, 1, \dots, \ell-1\}$ names the layers that feed layer $\ell$; it contains $\ell-1$, and for $\ell \ge 3$ it does not contain $\ell-2$ and contains at least one index at most $\ell-3$: the network has skip links, and its output is a weighted sum of the outputs of all its layers rather than of the last one alone. A vanilla feed-forward network is the case $\mathcal{J}_\ell = \{\ell-1\}$. These are the restrictions the source states for the learner's connection graph (Section 1.1); the [[hierarchical target network|target network's]] index set is restricted differently (Section 2): it is a subset of $\{0, 1, \dots, \ell-3\} \cup \{\ell-1\}$, so it may contain $\ell-2$ as a skip link, while the learner's may not. The two index sets are not the same set.

```quote
Here, $\sigma$ is the activation function and we pick $\sigma(z)=z^{2}$ in this paper, $\mathbf{M}_{\ell,j}$’s are weight matrices, and the final output $G(x)\in\mathbb{R}$ is a weighted summation of the outputs of all the layers.
The set $\mathcal{J}_{\ell}$ defines the connection graph.
We can handle any connection graph with the only restriction being there is at least one ‘‘skip link.’’66
6

In symbols, for every $\ell\geq 3$, we require $(\ell-1)\in\mathcal{J}_{\ell}$, $(\ell-2)\notin\mathcal{J}_{\ell}$ but $j\in\mathcal{J}_{\ell}$ for some $j\leq\ell-3$. As comparisons, the vanilla feed-forward network corresponds to $\mathcal{J}_{\ell}=\{\ell-1\}$, while ResNet [36] (with skip connection) corresponds to $\mathcal{J}_{\ell}=\{\ell-1,\ell-3\}$ with weight sharing (namely, $\mathbf{M}_{\ell,\ell-1}=\mathbf{M}_{\ell,\ell-3}$).
```

> [!notation]
> - $G$ — the learner network of a quadratic DenseNet.
> - $M_{\ell,j}$ — the weight matrix of the learner network from layer $j$ to layer $\ell$.
> - $\upsilon_\ell$ — the readout vector of layer $\ell$ of the learner network.
> - $\mathcal{J}_\ell$ — the set of layers whose outputs feed layer $\ell$ of the network.

## Remarks

- The paper writes the activation as `σ`; this note writes it $\varphi$. It writes the readout vectors as `u_ℓ`; this note writes them $\upsilon_\ell$.
- The source's analysis trains a re-parameterization of this network in which each weight matrix is written as a product of a fixed random matrix and trainable matrices; the network that is trained is described under [[layerwise-pretrained SGD]].
- The width of a layer is not fixed in advance by the algorithm; the source learns it from the rank of the trained matrices.
