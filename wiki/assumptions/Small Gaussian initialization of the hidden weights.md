---
type: assumption
summary: "Each hidden-layer weight is an independent centered Gaussian with variance one over d times k times the fourth power of log d."
axis: initialization
source: "[[shah2020pitfalls]]"
locator: "Theorem 1"
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Each hidden weight $w_{ij}$ is drawn independently from $\mathcal{N}(0,1/(dk\log^4 d))$ at initialization, where $d$ is the input dimension and $k$ the number of hidden units.

```quote
Then, given $d>\Omega(\sqrt{k}\log k)$ and initial $w_{ij}\sim\mathcal{N}(0,\frac{1}{dk\log^{4}d})$, after $O(1)$ iterations, mini-batch gradient descent (over $w$) with hinge loss
```

## Remarks

The source notes that this small Gaussian scale is common in deep learning theory and is chosen to reflect practical performance of neural networks; the theorem's conclusion is that after training the weights on the linear coordinate are of order $\sqrt{d}$ larger than those on the slab and noise coordinates.
