---
type: definition
kind: object
summary: The matrix of pairwise similarities between the activations a layer computes on a set of examples, with one entry for each pair of examples.
source: "[[kornblith2019similarity]]"
locator: "Section 3"
review: draft
---

Let a layer compute the activation vector $\psi_i \in \mathbb{R}^{m}$ on the example $x_i$, for $i = 1, \dots, n$, and let $\Psi \in \mathbb{R}^{n \times m}$ be the matrix whose row $i$ is $\psi_i^\top$. The **representational similarity matrix** of the layer on these examples is the $n \times n$ matrix

$$G = \Psi \Psi^\top, \qquad G_{ij} = \psi_i^\top \psi_j ,$$

whose entry $G_{ij}$ is the inner product between the activations on the examples $i$ and $j$. It measures the similarity of pairs of examples rather than of pairs of units, and two layers are compared by comparing their matrices $G$ and $G'$ entry by entry.

```quote
In neuroscience, such matrices representing the similarities between examples are called representational similarity matrices (Kriegeskorte et al., 2008a). [...] The elements of $XX^{\text{T}}$ and $YY^{\text{T}}$ are dot products between the representations of the $i^{\text{th}}$ and $j^{\text{th}}$ examples, and indicate the similarity between these examples according to the respective networks.
```

> [!notation]
> - $\psi_i$ — the activation vector that a layer computes on the example $x_i$.
> - $\Psi$ — the matrix of activations of one layer on the $n$ examples, in $\mathbb{R}^{n \times m}$: row $i$ is $\psi_i^\top$.
> - $G$ — the representational similarity matrix of a layer, $G = \Psi\Psi^\top$, with entries $G_{ij}$ between the examples $i$ and $j$.
> - $\mathrm{F}$ — the label of the Frobenius norm, in $\lVert \cdot \rVert_{\mathrm{F}}$.

## Remarks

- The matrix is unchanged when the activations are multiplied by an orthogonal matrix, and it changes under a general invertible linear map of the activations. This is why the indexes built on it, rather than the indexes invariant to invertible linear transformation, can compare layers wider than the number of examples ([[kornblith2019similarity]], Section 2).
- The inner product of two such matrices is $\langle G, G' \rangle = \operatorname{tr}(G G') = \lVert \Psi'^\top \Psi \rVert_{\mathrm{F}}^2$, so it measures the similarity of the two layers both as a similarity of their examples and as a similarity of their units ([[kornblith2019similarity]], Equation 1).
- The source writes the two activation matrices as `X` and `Y` and their similarity matrices as `XX^T` and `YY^T`. This wiki reserves $X$ for the matrix of training inputs, so this note writes the activation matrices $\Psi$ and $\Psi'$ and the similarity matrices $G$ and $G'$.
- The columns of the activations are centered before the similarity index is computed, but centering is no part of the matrix itself: it belongs to [[Centered kernel alignment (definition)]].
