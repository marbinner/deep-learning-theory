---
type: assumption
axis: target
summary: The target function is the map of a fully connected network of a given depth and width whose every layer applies the rectified linear unit.
source: "[[zeng2024expressive]]"
locator: "Section 3.1, Equation (6)"
review: draft
---

The target function is the map of a fully connected network of depth $\bar L$ and width $m$ whose every layer applies the rectified linear unit $\varphi(x) = \max(x, 0)$ to its pre-activation, with weight matrices $W_i^\star \in \mathbb{R}^{m \times m}$ and bias vectors $b_i^\star \in \mathbb{R}^{m}$ for $i = 1, \dots, \bar L$. The paper writes the target network as $\bar f$ and calls it a target FNN.

```quote
We use ${\texttt{FNN}}_{L,D}(\cdot;({\bm{W}}_{l})_{l=1}^{L},({\bm{b}}_{l})_{l=1}^{L})$ to denote a $L$-layer width-$D$ fully connected ReLU neural network with weight matrices ${\bm{W}}_{l}\in{\mathbb{R}}^{D\times D}$ and biases ${\bm{b}}_{l}\in{\mathbb{R}}^{D}$, where $l\in[L]$. The target FNN ${\macc@depth\char 1\relax\macc@set@skewchar\macc@nested@a 111{f}}$ and frozen FNN $f_{0}$ can be represented as follows:
```

> [!notation]
> - $\bar L$ — the depth of the target network.
> - $W_i^\star$ — the weight matrix of layer $i$ of the target network.
> - $b_i^\star$ — the bias vector of layer $i$ of the target network.

## Remarks

- The paper uses one width `D` for every layer of both networks and writes the target depth as `\bar L`; this note writes the width as $m$.
- The target network is the function the adapted network is to match; it is not a data distribution. The condition fixes the target function, not the labels of a sample.
