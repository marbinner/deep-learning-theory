---
type: definition
kind: procedure
axis: [architecture, initialization, algorithm]
summary: The first layer of a three-layer network stays random, the second takes one gradient step from zero, and the output weights are then trained by gradient descent with weight decay on fresh samples.
source: "[[nichani2023provable]]"
locator: "Section 2.1, Eq. (1) and Algorithm 1"
review: draft
---

The network has two hidden layers, of widths $m_1$ and $m_2$, and reads an input $x \in \mathbb{R}^d$:

$$f(x) = \frac{1}{m_2} \sum_{j=1}^{m_2} a_j \max\bigl(0,\, w_j^\top \varphi(V x) + b_j\bigr).$$

The rows of $V \in \mathbb{R}^{m_1 \times d}$ are drawn uniformly from the unit sphere, the output weights $a_j$ are independent random signs, and the weights $w_j \in \mathbb{R}^{m_1}$ and the biases $b_j$ start at zero. The matrix $V$ is never trained. The rest is trained on the [[squared loss]] in two stages, each on $n$ samples of its own.

1. All $w_j$ take one step of gradient descent with learning rate $\eta_1$. The biases are then drawn again, from a standard Gaussian.
2. The output weights $a_j$ are trained by gradient descent with learning rate $\eta_2$ and weight decay $\lambda$, with all other weights fixed.

> [!notation]
> - $V$ — the matrix of first-layer weights, random and not trained.
> - $a_j$ — the output weight of unit $j$ of the second hidden layer.
> - $\eta_1$ — the learning rate of the single step on the second layer.
> - $\eta_2$ — the learning rate of the output weights.

```quote
Our network is trained via layer-wise gradient descent with sample splitting. Throughout training, the first layer weights $V$ are held constant. First, the second layer weights $W$ are trained for $t=1$ timesteps. The biases $b_{i}$ are then reinitialized i.i.d from $\mathcal{N}(0,1)$. Next, the outer layer weights $a$ are trained for $t=T-1$ timesteps.
```

## Remarks

- The first layer is a set of random features. What is learned is one combination of these features in each unit of the second layer, and then a function of it.
- [[Layer-wise gradient descent]] is a similar procedure for two layers, in which the first layer is the one that is trained.
- The source numbers the widths from the output, so its `m_2` is $m_1$ here and its `m_1` is $m_2$. It writes the inner activation `σ_2`.
