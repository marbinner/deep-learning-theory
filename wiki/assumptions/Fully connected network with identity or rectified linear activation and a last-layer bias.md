---
type: assumption
summary: The network is a fully connected network of at least three layers with identity or ReLU activation and a bias vector on its output layer.
axis: architecture
source: "[[wang2023plateau]]"
locator: "Section 3, Eq. (1)"
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

The network is a fully connected network of depth $L \ge 3$,

$$g(x) = W^{(L)} \sigma\bigl( W^{(L-1)} \cdots \sigma(W^{(1)} x) \cdots \bigr) + b^{(L)},$$

with activation $\sigma$ equal either to the identity or to the ReLU function, output width equal to the number of classes $k$, and a bias vector $b^{(L)}$ on the output layer.

```quote
We consider an $r$-layer fully-connected neural network with $r$ at least three. Given input $x\in{\mathbb{R}}^{n_{0}},$ the network output is

$\displaystyle g(x):=V_{r}\sigma\left(V_{r-1}\cdots\sigma\left(V_{1}x\right)\cdots\right)+b,$

(1)

where $V_{i}\in{\mathbb{R}}^{n_{r}\times n_{r-1}}$ for each layer $i\in[r]$ and $b\in{\mathbb{R}}^{n_{r}}.$ Here the activation function $\sigma\left(\cdot\right)$ can be either identity function or ReLU function. The output layer width equals to the number of classes, i.e., $n_{r}=k.$
```

> [!notation]
> - $g$ — the network output.

## Remarks

- This is the network of [[wang2023plateau]], Section 3, Eq. (1). The source writes depth as `r` and layer matrices as `V_i`; this note uses the wiki's depth $L$ and layer matrices $W^{(l)}$.
- Bias terms may be present on all layers or only on the output layer in the source's experiments; Eq. (1) carries a bias on the output layer.
