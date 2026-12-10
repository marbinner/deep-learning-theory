---
type: assumption
summary: The network's output on an input is unchanged when the weight matrix or vector of a layer is multiplied by any positive constant.
axis: architecture
source: "[[zhang2019three]]"
locator: "Section 4.1, Eq. (8)"
review: draft
---

The output of the network is unchanged when the weights of a layer are scaled by a positive constant. For a layer $l$ to which [[Batch normalization (definition)|batch normalization]] is applied before the activation, with weight matrix $W^{(l)}$ and input $x$,

$$\mathrm{BN}(x; \alpha W^{(l)}) = \mathrm{BN}(x; W^{(l)}) \quad\text{for every } \alpha > 0 .$$

The same invariance holds for [[Layer normalization (definition)|layer normalization]] applied to the whole weight matrix of a layer, and for weight normalization applied to a weight vector, as [[vanlaarhoven2017l2]] states for all three layers (Section 1). What is fixed by the layer is the direction of the weights and not their norm.

```quote
However, for a network with Batch Normalization (BN), an $L_{2}$ penalty does not meaningfully constrain the reprsentation, because the network’s predictions are invariant to rescaling of the weights and biases. More precisely, if $\text{BN}(\mathbf{x};{\bm{\theta}}_{l})$ denotes the output of a layer with parameters ${\bm{\theta}}_{l}$ in which BN is applied before the activation function, then

$$\text{BN}(\mathbf{x};\alpha{\bm{\theta}}_{l})=\text{BN}(\mathbf{x};{\bm{\theta}}_{l})\text{,}$$

(8)

for any $\alpha>0$.
```

> [!notation]
> - $\alpha$ — the factor by which the weights of a layer are scaled.
> - $\mathrm{BN}$ — the output of a batch-normalized layer, as a function of its input and of its weights.

## Remarks

- The assumption is about the function the network computes, not about the loss: any objective built on the output inherits the invariance, while a loss that penalizes the parameters does not.
- [[vanlaarhoven2017l2]] states the invariance for batch, weight and layer normalization together (his Section 1 and Section 2) and draws the consequence that makes it matter here: the penalty can then be made arbitrarily small without changing the function.
- The source states the invariance for a rescaling of the weights and the biases of a layer together, and the formula above scales the weight matrix. A change of the bias alone does not change the output of a batch-normalized layer either, because the subtraction of the mean removes it.
