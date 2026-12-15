---
type: assumption
title: "Every layer of the network is nonexpansive"
summary: Every affine map of the network has spectral norm at most one and every activation is 1-Lipschitz, so the whole network is 1-Lipschitz and perturbations of the input stay small at every layer.
axis: architecture
source: "[[murari2026universal]]"
locator: "Section 1, Eq. (1) and the paragraph after it; Section 4, the families R, G, P, A"
implies: ["[[One-Lipschitz activation]]"]
review: draft
---

Every affine map $A_\ell(x) = W^{(\ell)} x + b^{(\ell)}$ of the network has spectral norm at most one, $\lVert W^{(\ell)} \rVert \le 1$, and every activation is 1-Lipschitz in the Euclidean norm — the [[One-Lipschitz activation|one-Lipschitz activation]] condition — so that the network as a whole is 1-Lipschitz:

$$\lVert f(x) - f(y) \rVert \le \lVert x - y \rVert \qquad \text{for all } x, y.$$

Because 1-Lipschitz maps are closed under composition, the constraint is imposed layer by layer and holds at every intermediate layer, not only between the input and the output. The activation may be the rectified linear unit or any other 1-Lipschitz map. The source states the condition for feed-forward networks of this form, and its three feed-forward families — GroupSort networks, deep spline networks and absolute-value networks — are each an affine map with spectral norm at most one followed by a 1-Lipschitz activation. Its fourth family, the residual networks, alternates affine nonexpansive maps with residual blocks of the gradient-step form $x \mapsto x - W^\top \varphi(Wx + b)$, the block's weight matrix with spectral norm at most $\sqrt{2}$ and $\varphi$ the rectified linear activation: the block is not an affine map followed by an activation, so it is nonexpansive in itself rather than of the feed-forward form ([[murari2026universal]], Section 4). Any $L$-Lipschitz map is recovered by rescaling a 1-Lipschitz one, so the bound one is stated for is a matter of notation (Section 1).

```quote
A natural way to impose such control is through a Lipschitz constraint. For $L>0$, a map $f:\mathbb{R}^{n}\to\mathbb{R}^{m}$ is $L$-Lipschitz with respect to the Euclidean norm if [...] In this work, we focus on $1$-Lipschitz maps, also referred to as nonexpansive maps, for two reasons. First, they are closed under composition, allowing us to design $1$-Lipschitz neural networks by imposing nonexpansiveness on each layer. [...] A common approach is to enforce nonexpansiveness at the level of individual layers. For feedforward networks, this can be achieved by combining affine maps $x\mapsto Wx+b$ with $\|W\|_{2}\leq 1$ and $1$-Lipschitz activation functions.
```

> [!notation]
> - $A_\ell$ — the affine map of layer $\ell$: $W^{(\ell)} x + b^{(\ell)}$ with weight matrix $W^{(\ell)}$ and bias $b^{(\ell)}$.

## Remarks

- The condition restricts the architecture only: it says nothing about the target, the data, the loss or how the weights are found.
- It is stronger than a bound on the Lipschitz constant of the network as a whole: a network whose Lipschitz constant is one need not decompose into nonexpansive layers. The source notes that global Lipschitz guarantees can also be obtained without layerwise constraints, for instance through semidefinite constraints coupling the weight matrices of different layers, and studies only the layerwise ones (Section 1).
- The bound is on the spectral norm in the Euclidean norm at every input and output coordinate; [[The weights of a zero-padded convolutional network satisfy a product bound]] bounds a product of induced infinity norms and is a different condition, met by networks that are not 1-Lipschitz in the Euclidean norm.
- The condition rules out unbounded amplification at every layer, which is what "perturbations stay small at every layer" means for this page; a network that meets it has [[Lipschitz constant]] at most one.