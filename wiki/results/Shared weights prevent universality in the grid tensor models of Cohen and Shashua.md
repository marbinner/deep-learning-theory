---
type: result
aliases: ["Weight sharing breaks the universality of a convolutional network at every depth"]
summary: "In the shallow and deep grid tensor models of Cohen and Shashua, sharing pointwise filters forces symmetries that exclude some scores."
rigor: proved
kind: proposition
provenance: published
source: "[[cohen2016convolutional]]"
locator: "Section 5.6.1, with Claims 14 to 16"
architectures: ["[[Convolutional networks]]"]
about: ["[[Convolutional networks]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
review: draft
---

Consider the shallow and deep networks in [[A convolutional rectifier network with max pooling realizes every grid tensor on a finite set of templates]]. Share the coefficients of their $1\times 1$ filters across all positions. For every choice of activation and pooling in these models, the grid tensor of scores is symmetric under every permutation of its modes in the shallow case, and under exchange of the first and second halves of its modes in the deep case. Neither family can realize all grid tensors.

Depth can still save width. Compare the deep network with a shallow one whose weights may vary by position.

- With linear activation and product pooling, take linearly independent representation functions and draw the weights of the deep network from a continuous distribution. With probability one the shallow network needs at least $\min\{r_0, M\}^{N/2}$ hidden channels to realize the same score.
- With rectified linear activation and max pooling, the construction with a non-degenerate first layer gives scores that require at least $\min\{r_0, M\}^{N/2} \cdot 2/(MN)$ shallow channels. If covering templates exist and the weights have a continuous, everywhere positive density, there is also a positive probability that one shallow channel suffices.

```quote
A shallow ConvNet with shared weights produces grid tensors through the shared generalized CP decomposition (eq. 15). [...] Obviously not all tensors share this property, so indeed a shallow ConvNet with weight sharing is not universal. A deep ConvNet with shared weights produces grid tensors through the shared generalized HT decomposition (eq. 16). [...] Although this property is much less stringent than symmetry, it is still not met by most tensors, and so a deep ConvNet with weight sharing is not universal either.
```

> [!notation]
> - $r_0$ — the number of channels of the first hidden layer of the deep network.

## Proof

In the source, Section 5.6. The two obstructions to universality are the symmetries that the shared generalized CP and hierarchical Tucker decompositions (equations 15 and 16) force on the grid tensor. The depth-efficiency statements are Claims 14, 15 and 16: the first is an adaptation of theorem 1 of the source's earlier work, the second copies the explicit weight setting of Claim 9, which does not depend on the spatial location and so applies unchanged with sharing, and the third builds a basic tensor that a shallow network with one channel realizes.

## Remarks

- The obstructions are stated for the grid tensor of the score function on a finite set of templates, and the same covering-template assumption as in [[A convolutional rectifier network with max pooling realizes every grid tensor on a finite set of templates]] is in the background.
- The statement is about what the architecture can represent, and says nothing about training: a network that is not universal may still fit and generalise on the data it is given.
- The source's symbols are `M`, `N`, `Z`, `r_0` as in [[A convolutional rectifier network with max pooling realizes every grid tensor on a finite set of templates]], and `l` for the index of a hidden layer; the notation `eq. 15` and `eq. 16` are the equations of the source.