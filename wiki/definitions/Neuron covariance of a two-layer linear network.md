---
type: definition
kind: quantity
aliases: [Gram matrix of the stacked factors of a two-layer linear network]
summary: The sum over the hidden units of a two-layer linear network of the outer product of the unit's stacked output and input weights, a matrix whose size does not depend on the width.
source: "[[zhang2026global]]"
locator: "Section 2"
uses: ["[[Deep linear network (definition)]]"]
models: ["[[Deep linear network]]"]
review: draft
---

Let a [[deep linear network (definition)|linear network]] with $L = 2$ have width $m$, weight matrices $W^{(1)} \in \mathbb{R}^{m \times d}$ and $W^{(2)} \in \mathbb{R}^{c \times m}$, and end-to-end matrix $Z = W^{(2)} W^{(1)}$. Stack the output weights of the units on their input weights,

$$F = \begin{pmatrix} W^{(2)} \\ W^{(1)\top} \end{pmatrix} \in \mathbb{R}^{(c+d) \times m} ,$$

so that column $j$ of $F$ holds all the weights of unit $j$. The **neuron covariance** is the uncentred second moment of the columns,

$$\Gamma = F F^\top = \begin{pmatrix} W^{(2)} W^{(2)\top} & Z \\ Z^\top & W^{(1)\top} W^{(1)} \end{pmatrix} .$$

It has $(c+d)(c+d+1)/2$ distinct entries at every width $m$.

```quote
With $W_{t}:=\binom{U_{t}}{V_{t}}$, define the uncentered covariance $$\Sigma_{t}:=\tfrac{1}{n}W_{t}W_{t}^{\top}=\begin{pmatrix}\Sigma^{u}_{t}&\Sigma^{uv}_{t}\\
\Sigma^{vu}_{t}&\Sigma^{v}_{t}\end{pmatrix}$$ [...] The hidden blocks $\Sigma^{u}_{t},\Sigma^{v}_{t}$ do not enter the loss, but govern the predictor’s motion.
```

> [!notation]
> - $Z$ — the end-to-end matrix of the linear network, $Z = W^{(L)} \cdots W^{(1)}$.
> - $F$ — the weights of the two-layer linear network stacked with one column for each hidden unit: its output weights above its input weights.
> - $\Gamma$ — the neuron covariance, $\Gamma = F F^\top$.

## Remarks

- The off-diagonal block is what the network computes. The two diagonal blocks do not enter the loss, and they set how fast the off-diagonal block moves.
- The source divides by the width: its network computes `VUᵀ/n` for a width `n`, its covariance is `WWᵀ/n`, and its gradient flow runs `n` times faster. In the weights divided by the square root of the width all of these are the quantities of this note, with ordinary gradient flow. The source stacks the input weights above the output weights.
- The hidden Gram matrices $W^{(2)\top}W^{(2)}$ and $W^{(1)}W^{(1)\top}$ of [[Balancedness and conservation laws]] are of size $m \times m$ and compare units with each other. The blocks of $\Gamma$ are sums over units.
