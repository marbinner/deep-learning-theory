---
type: result
summary: A fully convolutional network with zero padding and kernel size three approximates every continuous function on a compact set of tensors at depth two, three or $d - 1$, and one layer fewer does not.
rigor: proved
kind: theorem
provenance: published
source: "[[hwang2026universal]]"
locator: "Eq. (22) and Theorem 1, with Propositions 4 and 5 and Lemma 11"
architectures: ["[[Convolutional networks]]"]
about: ["[[Convolutional networks]]"]
assumes: ["[[Continuous target on a compact domain]]"]
independent-of: [data, initialization, objective, algorithm, regime]
review: draft
---

Consider fully convolutional networks from $\mathbb{R}^{c \times d}$ to $\mathbb{R}^{c' \times d}$ with zero padding, kernels of size three and unrestricted hidden channel counts. The same continuous, non-polynomial activation acts entrywise between consecutive convolutional layers. The last convolution gives the output directly.

For any input and output channel counts $c,c'$, the minimum depth that allows uniform approximation of every continuous map on every compact subset of the input space is

$$N_{\mathrm{d}} = \begin{cases} 2 & \text{if } d = 1, 2 \\ 3 & \text{if } d = 3 \\ d - 1 & \text{if } d \ge 4 \end{cases}$$

convolutional layers. For each spatial length there is a compact set on which one layer fewer does not suffice.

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
- With circular padding a cyclic shift of the input shifts the output in the same way. Zero padding can break this symmetry. The boundary effect can propagate to the interior as the network gets deeper (Section 2 and Remark 10 of the source).
- The source's symbols are `d` for the spatial dimension, `c` and `c'` for the numbers of channels, `N` for the number of layers and `\sigma` for the activation; this wiki writes the activation $\varphi$ and counts layers as in [[Notation for data and models]], so the source's `N` is the number of convolutional layers and not the depth $L$ of a network with a linear output layer.