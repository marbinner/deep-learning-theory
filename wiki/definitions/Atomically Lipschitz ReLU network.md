---
type: definition
kind: object
summary: "A ReLU network of at least two affine layers whose product of the induced infinity norms of its weight matrices is at most a budget kappa."
axis: architecture
source: "[[huster2018limitations]]"
locator: "Definition 2"
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

For a budget $\kappa>0$, an **atomically Lipschitz ReLU network** in the class $\mathcal{A}_\kappa^\infty$ is a network

$$f = A_L \circ \varphi \circ A_{L-1} \circ \cdots \circ \varphi \circ A_1, \qquad A_l(x) = W^{(l)} x + b^{(l)},$$

of $L \ge 2$ affine layers, with the ReLU activation $\varphi$ applied between consecutive affine layers, whose weight matrices satisfy

$$\prod_{l=1}^{L} \lVert W^{(l)} \rVert_\infty \le \kappa,$$

where $\lVert W^{(l)} \rVert_\infty$ is the induced infinity norm of layer $l$'s weight matrix, the largest absolute row sum of the matrix. The bound is the product over the layers of the induced infinity norms; the biases do not enter it.

```quote
Let $\mathcal{A}_{k}^{p}$ be the set of neural networks with an atomic Lipschitz bound of k in $L_{p}$ space: $$\mathcal{A}_{k}^{p}\triangleq\Big\{l_{W_{n},b_{n}}\circ\dots\circ ReLU\circ l_{W_{1},b_{1}}\mid\prod_{i}\|W_{i}\|_{p}\leq k,n\geq 2\Big\}$$ (7)
```

> [!notation]
> - $\kappa$ — the budget on the product of induced infinity norms; the source writes it $k$.
> - $\mathcal{A}_\kappa^\infty$ — the class of atomically Lipschitz ReLU networks with $L_\infty$ budget $\kappa$; the source writes it with a script A, the budget $k$ and the superscript $p$, and this note takes $p=\infty$.
> - $A_l$ — the affine map of layer $l$, $x \mapsto W^{(l)} x + b^{(l)}$; the source writes it $l_{W_i,b_i}$.

## Remarks

- The source writes the budget as `k`, the class as `\mathcal{A}_{k}^{p}` and the affine layer as `l_{W_{i},b_{i}}`; this note writes the budget $\kappa$ and the layer $A_l$, because the wiki reserves $l$ for the layer index and $k$ for an index or count.
- The source focuses on the $L_\infty$ case; the class with $p=\infty$ is the one of Theorem 4.1. Because $\lVert W \rVert_2 \le \lVert W \rVert_\infty$, the source notes that the limitation also applies to the $L_2$ atomic class.
- The absolute value function is in $\mathcal{A}_2^\infty$ but not in $\mathcal{A}_1^\infty$ (Eq. (8)).
