---
type: result
kind: proposition
summary: A correlation layer shifts with its input, so a composition of them is a network that is equivariant to the shifts of its grid.
rigor: proved
provenance: published
source: "[[cohen2016group]]"
locator: "Eq. (8), Section 5"
assumes: ["[[Convolutional network (definition)]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
architectures: ["[[Convolutional networks]]"]
review: draft
---

Let $Z$ be a tensor of $c$ channels over the $d$ positions of a grid, $\Psi$ one [[Convolutional network (definition)|convolutional layer with no pooling]] of [[Convolutional networks]] with the kernel coefficients $\Gamma^{(i,o)}$, and $M_\gamma$ a shift of the grid by an offset $\gamma$ that maps the grid to itself. Then

$$\Psi(M_\gamma Z) = M_\gamma \Psi(Z),$$

so a composition of such layers with a pointwise activation between them is a translation-equivariant network in the sense of [[Equivariant network (definition)]]: shifting the input shifts the activation of every layer by the same shift.

```quote
Using the substitution $y\rightarrow y+t$, and leaving out the summation over feature maps for clarity, we see that a translation followed by a correlation is the same as a correlation followed by a translation: [...] And so we say that “correlation is an equivariant map for the translation group”, or that “correlation and translation commute”. Using an analogous computation one can show that also for the convolution, $[L_{t}f]*\psi=L_{t}[f*\psi]$.
```

> [!notation]
> - $c$ — the number of channels of the input of a convolutional layer.
> - $\Psi$ — one convolutional layer: the map from its input tensor to its output tensor, written by the formula above.
> - $M_\gamma$ — the shift of the grid by the offset $\gamma$, as an action on a tensor: it moves the value at one position to another position.
> - $\gamma$ — the displacement of one position of the grid from another: the shift of a layer's window.

## Proof

Eq. (8) of [[cohen2016group]]: substitute the shifted position for the summation variable and read the result as a shift of the correlation. The source derives it for the correlation, and says that the same computation gives it for the convolution, since the two differ by a reflection of the filter. A pointwise activation is applied to every entry and so commutes with a shift of the positions: Eq. (15) of the source says that the composition operator and the left transformation operator commute.

## Remarks

- The identity is exact only where the shift maps the grid to itself and the window stays inside it. The source states it with the qualification that the layers of a convolutional network are translation equivariant up to edge effects ([[cohen2016group]], Section 1), and its derivation sums over the whole grid, which has no boundary.
- The statement is about one layer and says nothing about what the network learns: the equivariance holds for every choice of the coefficients $\Gamma^{(i,o)}_p$, and in particular for a random one.
- The layer is not equivariant to the rotations of the grid: the source's Eq. (9) says that the correlation of a rotated input is the rotation of the correlation with the inverse-rotated filter, which is [[A planar correlation is not equivariant to rotations]].
- Weight sharing is what makes the identity hold with one kernel. [[novak2019bayesian]] states the contrast in Section 5.1: a locally connected network is a convolutional network without weight sharing between spatial locations, it preserves the connectivity pattern and thus the topology of a convolutional network, and it does not possess the equivariance property — if an input is translated, the latent representation of a locally connected network is completely different rather than also being translated.