---
type: definition
kind: object
axis: architecture
summary: "A convolutional layer with no pooling: one window of spatial positions read with one shared kernel at every position, so the layer is translation equivariant and its output has the shape of its input."
source: "[[cohen2016group]]"
locator: "Eq. (8), Section 5"
review: draft
---

Let $Z$ be the input of a layer: a tensor of $c$ channels over the $d$ positions of a grid, so that $Z_{i,j}$ is the entry of channel $i$ at position $j$. A **convolutional layer with no pooling** applies one kernel to a window of spatial positions and of channels at every position, and then a pointwise activation:

$$\Psi_{o,j} = \varphi\Bigl(b^{(o)} + \sum_{i=1}^{c} \sum_{p \in \mathcal{W}} \Gamma^{(i,o)}_p \, Z_{i,\,j+p}\Bigr),$$

where $o$ runs over the $c'$ output channels, $\mathcal{W}$ is the window of offsets that one output entry reads and has $w$ elements, $\Gamma^{(i,o)}_p$ is the coefficient of kernel $o$ at offset $p$ for input channel $i$, and $b^{(o)}$ is the bias of output channel $o$. Let $M_\gamma$ be the shift of the grid by an offset $\gamma$ that maps the grid to itself, $(M_\gamma Z)_{i,j} = Z_{i,\,j-\gamma}$. The layer is **translation equivariant** when shifting the input shifts the output by the same shift, $\Psi(M_\gamma Z) = M_\gamma \Psi(Z)$. A **translation-equivariant convolutional network** is a composition of such layers, with no pooling between them and no dense layer at the end, so that its output has the same shape as its input.

```quote
Using the substitution $y\rightarrow y+t$, and leaving out the summation over feature maps for clarity, we see that a translation followed by a correlation is the same as a correlation followed by a translation: [...] And so we say that “correlation is an equivariant map for the translation group”, or that “correlation and translation commute”. Using an analogous computation one can show that also for the convolution, $[L_{t}f]*\psi=L_{t}[f*\psi]$.
```

> [!notation]
> - $Z$ — the input of a convolutional layer: a tensor of $c$ channels over $d$ positions of a grid.
> - $\Psi$ — one convolutional layer: the map from its input tensor to its output tensor, written by the formula above.
> - $c$ — the number of channels of the input of a convolutional layer.
> - $\mathcal{W}$ — the window of offsets that one output entry reads: the support of the kernel, the receptive field of the layer in space.
> - $\Gamma^{(i,o)}_p$ — the coefficient of kernel $o$ at offset $p$, for input channel $i$.
> - $M_\gamma$ — the shift of the grid by the offset $\gamma$, as an action on a tensor: it moves the value at one position to another position.
> - $\gamma$ — the displacement of one position of the grid from another: the shift of a layer's window.

## Remarks

- The two design choices that give the layer its name are visible in the formula and neither mentions the data: the sum runs over a window $\mathcal{W}$ of a few positions, which is the **locality** of the layer, and the same coefficients $\Gamma^{(i,o)}_p$ multiply the window at every position, which is the **weight sharing**. The source defines locality this way, the layer output at a certain geometric point of the domain depending only on a small neighbourhood of that point ([[yarotsky2022universal]], opening of Section 3).
- Weight sharing is what makes this a convolution and not a locally connected layer: the latter reads the same window at every position with its own coefficients, so it has about $d$ times as many parameters and is not translation equivariant. The two have the same pattern of connections, and [[novak2019bayesian]] show that in the wide Bayesian limit without pooling the two give the same Gaussian process.
- The shift $M_\gamma$ acts on the grid. On a grid with a boundary the identity $\Psi(M_\gamma Z) = M_\gamma \Psi(Z)$ holds only where both sides are defined, and the source says so: the layers of a convolutional network are translation equivariant up to edge effects ([[cohen2016group]], Section 1). This definition takes the grid on which the shift is a symmetry of the grid, which is what makes the identity exact.
- The definition is about the layers, not about the function that a trained network computes. It is the case of [[Equivariant network (definition)]] for the group of shifts of a grid, and [[A network is equivariant if and only if its linear layers are group convolutions]] says that a group convolutional layer is the general form of an equivariant linear layer for a compact group.
- The number of trainable parameters of the layer is $w \cdot c \cdot c'$ for all its kernels and does not grow with the number $d$ of positions: this is the parameter saving that weight sharing makes. [[cohen2016group]] uses it to hold the parameter count fixed while it widens the representation: replacing a planar convolution by a $p4m$ one makes the feature maps eight times larger at a constant number of filters, so the source divides the number of filters of each $p4m$ layer by roughly $\sqrt{8} \approx 3$, which leaves the number of parameters approximately invariant while the internal representation grows. The network that uses the wider representation is the more accurate of the two: on CIFAR-10 a $p4m$ All-CNN reaches 7.59% test error at 1.22M parameters against 9.44% at 1.37M for the planar All-CNN, and a $p4m$ ResNet44 reaches 6.46% at 2.62M against 9.45% at 2.64M for the planar one ([[cohen2016group]], Section 8.2, Table 2).
- Pooling is left out on purpose: pooling subsamples the grid and so erodes the translation equivariance that the layers keep. [[yarotsky2022universal]] shows that with pooling the architecture approximates every continuous map, with no condition on the target ([[A convnet with pooling approximates every continuous map]]), and [[novak2019bayesian]] shows that in the wide Bayesian limit without pooling weight sharing changes nothing ([[In the wide Bayesian limit without pooling weight sharing changes nothing]]).
