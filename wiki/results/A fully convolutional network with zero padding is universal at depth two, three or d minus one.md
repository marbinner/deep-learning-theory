---
type: result
summary: A fully convolutional network with zero padding and kernel size three approximates every continuous function on a compact set of tensors at depth two, three or $d - 1$, and one layer fewer does not.
rigor: proved
kind: theorem
provenance: published
source: "[[hwang2026universal]]"
locator: "Theorem 1, with Propositions 4 and 5 and Lemma 11"
architectures: ["[[Convolutional networks]]"]
about: ["[[Convolutional networks]]"]
assumes: ["[[Continuous target on a compact domain]]"]
independent-of: [data, initialization, objective, algorithm, regime]
review: draft
---

A fully convolutional network with zero padding — layers of convolution with a kernel of size three, each followed by one activation applied to every entry, mapping $\mathbb{R}^{c \times d}$ to $\mathbb{R}^{c' \times d}$ — approximates every continuous function on a compact set $K \subset \mathbb{R}^{c \times d}$ in the uniform norm, once the network has

$$N_{\mathrm{d}} = \begin{cases} 2 & \text{if } d = 1, 2 \\ 3 & \text{if } d = 3 \\ d - 1 & \text{if } d \ge 4 \end{cases}$$

layers, for every number of input and output channels $c, c'$ and every non-polynomial continuous activation; and on some compact set one layer fewer does not approximate every such function. The depth is the number of convolutional layers, the layers between them being the activations.

```quote
For a spatial dimension $d\in\mathbb{N}$, channel sizes $c,c^{\prime}\in\mathbb{N}$, and a non-polynomial continuous activation function $\sigma$, the minimum depth $N_{\mathrm{d}}$ required for three-kernel CNNs to achieve the UAP in the continuous function space from any arbitrary compact set $K\subset\mathbb{R}^{c\times d}$ to $\mathbb{R}^{c^{\prime}\times d}$ is given by [...] holds for an arbitrary compact set $K\subset\mathbb{R}^{c\times d}$, and there exists a compact set $K\subset\mathbb{R}^{c\times d}$ such that the following relation holds: [...]
```

> [!notation]
> - $c$ — the number of channels of the input of a fully convolutional network, and $c'$ that of its output.
> - $N_{\mathrm{d}}$ — the minimum number of convolutional layers of a shallow, wide network with kernel size three that approximates every continuous function on a compact set, as a function of the spatial dimension $d$.

## Proof

In the source, Section 4.3: Proposition 5 gives sufficiency of $d - 1$ layers for $d \ge 4$, by building every monomial of the input components at every output position and applying the Stone–Weierstrass theorem; Proposition 4 shows that two layers do not suffice for $d = 3$, by the translation equivariance a shallow zero-padding network keeps; Lemma 11 covers $d = 2$ and $d = 3$ with $d$ layers. The proofs of the propositions are in Appendix B.

## Remarks

- The theorem is about approximation, not about learning: it says that a setting of the weights exists that is within any given uniform error, and says nothing about training finding one.
- The activation has to be continuous and non-polynomial; the depth count is for a kernel of size three. Remark 12 of the source says the argument extends to other kernel sizes for which the constant function propagates fast enough from the edge to the centre, and does not prove it.
- Zero padding is what makes the theorem true: with cyclic padding a shallow network is translation equivariant and cannot approximate an arbitrary tensor-to-tensor function (Proposition 4 and Remark 10 of the source). The theorem is a statement about a network whose input and output have the same spatial shape.
- The source's symbols are `d` for the spatial dimension, `c` and `c'` for the numbers of channels, `N` for the number of layers and `\sigma` for the activation; this wiki writes the activation $\varphi$ and counts layers as in [[Notation for data and models]], so the source's `N` is the number of convolutional layers and not the depth $L$ of a network with a linear output layer.