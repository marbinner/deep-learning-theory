---
type: result
summary: Weight sharing breaks the universality of a convolutional network at every depth, while depth efficiency against a shallow network without sharing stays.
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

Replace the $1\times 1$ convolutions of the networks of [[A convolutional rectifier network with max pooling realizes every grid tensor on a finite set of templates]] by standard convolutions, in which the same coefficients are used at every spatial location: universality is then lost at any depth and for any activation and pooling operator. A shallow network with shared weights produces only grid tensors that are symmetric under every permutation of their modes, and a deep one only grid tensors that do not change when the first half of their modes is swapped with the second; most tensors have neither property, so neither network is universal. Depth efficiency survives it: with linear activation and product pooling a deep network with shared weights still produces, with probability one, a score function that a shallow network without sharing cannot realize with fewer than $\min\{r_0, M\}^{N/2}$ hidden channels, and with rectified linear activation and max pooling there are weight settings — the first layer non-degenerate, as the source's constructions of Claims 9 and 10 require — that need a shallow network of more than $\min\{r_0, M\}^{N/2} \cdot 2/(MN)$ channels, while with positive probability a random setting is realized by a shallow network with a single channel.

```quote
A shallow ConvNet with shared weights produces grid tensors through the shared generalized CP decomposition (eq. 15). [...] Obviously not all tensors share this property, so indeed a shallow ConvNet with weight sharing is not universal. A deep ConvNet with shared weights produces grid tensors through the shared generalized HT decomposition (eq. 16). [...] Although this property is much less stringent than symmetry, it is still not met by most tensors, and so a deep ConvNet with weight sharing is not universal either.
```

> [!notation]
> - $r_0$ — the number of channels of the first hidden layer of the deep network.

## Proof

In the source, Section 5.6. The two obstructions to universality are the symmetries that the shared generalized CP and hierarchical Tucker decompositions (equations 15 and 16) force on the grid tensor. The depth-efficiency statements are Claims 14, 15 and 16: the first is an adaptation of theorem 1 of the source's earlier work, the second copies the explicit weight setting of Claim 9, which does not depend on the spatial location and so applies unchanged with sharing, and the third builds a basic tensor that a shallow network with one channel realizes.

## Remarks

- The source states that introducing weight sharing into the `1×1` conv operators, "thereby limiting the general locally-connected linear mappings to be standard convolutions, disrupts universality, but leaves depth efficiency intact" (line 1216, the recapitulation of Section 5.6). The result of this note is the first half of that sentence.
- The obstructions are stated for the grid tensor of the score function on a finite set of templates, and the same covering-template assumption as in [[A convolutional rectifier network with max pooling realizes every grid tensor on a finite set of templates]] is in the background.
- The statement is about what the architecture can represent, and says nothing about training: a network that is not universal may still fit and generalise on the data it is given.
- The source's symbols are `M`, `N`, `Z`, `r_0` as in [[A convolutional rectifier network with max pooling realizes every grid tensor on a finite set of templates]], and `l` for the index of a hidden layer; the notation `eq. 15` and `eq. 16` are the equations of the source.