---
type: assumption
summary: The training loss of a linear network depends on the weights only through the product of the weight matrices, and it is a differentiable function of that product.
axis: objective
source: "[[zhang2026global]]"
locator: "Section 1, setup before Assumption 1.1"
uses: ["[[Deep linear network (definition)]]"]
models: ["[[Deep linear network]]"]
review: draft
---

The training loss of a [[deep linear network (definition)|linear network]] is

$$\mathcal{L}(\theta) = \mathcal{J}(Z), \qquad Z = W^{(L)} \cdots W^{(1)} \in \mathbb{R}^{c \times d} ,$$

for a differentiable function $\mathcal{J}$ of the end-to-end matrix. How smooth $\mathcal{J}$ has to be, a statement says.

```quote
Its predictor is $\Sigma^{vu}:=VU^{\top}/n$, and its factor objective is $\mathcal{L}(U,V):=\ell(VU^{\top}/n)$ for a differentiable predictor loss $\ell:\mathbb{R}^{d_{v}\times d_{u}}\to\mathbb{R}$.
```

> [!notation]
> - $\mathcal{J}$ — the loss as a function of the end-to-end matrix.
> - $Z$ — the end-to-end matrix of the linear network, $Z = W^{(L)} \cdots W^{(1)}$.

## Remarks

- The empirical risk of a linear network is of this form for every dataset and every differentiable loss on one example. The dataset and the task enter through $\mathcal{J}$ alone, so a statement for every $\mathcal{J}$ is a statement for every dataset.
- Convexity is not asked for. With it, and with smoothness, the condition is [[Smooth convex loss of a linear network]].
- A penalty on the weights, such as weight decay, is not a function of $Z$ and is excluded.
- The source states the case of two factors and divides the product by the width.
