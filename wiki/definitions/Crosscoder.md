---
type: definition
kind: object
axis: architecture
summary: A sparse dictionary whose encoder reads the activations of several layers or models at once and whose decoders reconstruct each of them.
uses: ["[[Transcoder]]"]
source: "[[Lindsey et al. 2024]]"
locator: "Section 2"
review: draft
---

A **crosscoder** for a set of layers, or of models, is a sparse dictionary whose encoder reads the activations of every one of them and whose decoders reconstruct each one. With $a^{(l)}$ the activation at layer $l$, $\Lambda$ the set of layers it is trained on, and $z$ the vector of feature activations, it computes

$$z(a) = \operatorname{ReLU}\Bigl(\sum_{l \in \Lambda} E^{(l)} a^{(l)} + b\Bigr), \qquad \hat a^{(l)} = U^{(l)} z(a) + c^{(l)} ,$$

and is trained by minimizing

$$\sum_{l \in \Lambda} \lVert a^{(l)} - \hat a^{(l)} \rVert^2 + \sum_i z_i(a) \sum_{l \in \Lambda} \lVert u_i^{(l)} \rVert ,$$

where $u_i^{(l)}$ is the $i$-th column of $U^{(l)}$, the decoder vector of feature $i$ at layer $l$; $z$ and $U^{(l)}$ are the code and the decoder of a [[Transcoder]]. The source writes the penalty with no coefficient and says it uses a fixed L1 coefficient for the sparsity penalty. Each feature therefore has one encoder vector in each layer it reads and one decoder vector in each layer it writes to, and its activation is shared across all of them. An autoencoder is the case of one layer whose decoder reconstructs the activation it reads; a transcoder is the case of one layer whose decoder reconstructs the output of the sublayer instead.

```quote
Where autoencoders encode and predict activations at a single layer, and transcoders use activations from one layer to predict the next, a crosscoder reads and writes to multiple layers (subject to causality constraints we may wish to impose, we'll discuss this later). [...] We can think of autoencoders and transcoders as special cases of the general family of crosscoders. The basic setup of a crosscoder is as follows.
```

> [!notation]
> - $\operatorname{ReLU}$ — the rectifier, applied to each entry: the negative entries become zero.
> - $a^{(l)}$ — the activation at layer $l$, the vector that the crosscoder reads there and reconstructs.
> - $\Lambda$ — the set of layers, or of models, that a crosscoder is trained on.
> - $E^{(l)}$ — the encoder matrix of a crosscoder at layer $l$.

## Remarks

- The source writes `f(x_j)` for $z$, `a^l(x_j)` for $a^{(l)}$, `W^l_enc` for $E^{(l)}$, `W^l_dec` for $U^{(l)}$, `b_enc` for $b$ and `b^l_dec` for $c^{(l)}$.
- The penalty is the one the source calls the L1-of-norms version: the activation of each feature is multiplied by the sum over layers of the norm of its decoder vector there. The source compares it with an L2-of-norms version, which makes the loss of a crosscoder lower than the sum of the losses of per-layer autoencoders and encourages features to spread across layers; it reports that all its experiments use the L1 version, which it says keeps the losses comparable and exposes a mix of shared and model-specific features.
- A crosscoder that reads several models at once is the same object with the models in place of the layers; the source calls the comparison of two models with it model diffing.
