---
type: assumption
summary: "A one-hidden-layer ReLU network of width k has output weights drawn independently as plus or minus 1 over the square root of k and held fixed."
axis: architecture
source: "[[shah2020pitfalls]]"
locator: "Theorem 1"
models: ["[[Two-layer network]]"]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

The network is a one-hidden-layer ReLU network $f(x)=\sum_{j=1}^k v_j\,\operatorname{ReLU}(\sum_{i=1}^d w_{ij}x_i)$ with $k$ hidden units. Its output weights are independent, each equal to $1/\sqrt{k}$ or $-1/\sqrt{k}$ with probability $1/2$, and the result updates only the hidden weights $w_{ij}$.

```quote
Let $f(x)=\sum_{j=1}^{k}v_{j}\cdot\textrm{ReLU}(\sum_{i=1}^{d}w_{i,j}x_{i})$ denote a one-hidden-layer neural network with $k$ hidden units and ReLU activations.
Set $v_{j}=\pm\nicefrac{{1}}{{\sqrt{k}}}$ w.p. $\nicefrac{{1}}{{2}}$ $\forall j\in[k]$.
```

> [!notation]
> - $v_j$ — the fixed output weight of hidden unit $j$.
> - $\operatorname{ReLU}$ — the rectified linear unit activation.

## Remarks

The output weights are not trained in Theorem 1; mini-batch gradient descent is taken over the hidden weights. The theorem's initialization of the hidden weights is a separate condition.
