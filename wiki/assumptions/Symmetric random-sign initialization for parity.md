---
type: assumption
summary: "Half the hidden units have random-sign input weights, random-sign output weights and evenly spaced biases; the other half copy the weights and biases with opposite output weight."
axis: initialization
source: "[[qiu2024complexity]]"
locator: "Appendix B.1.3"
review: draft
---

A two-layer network with an even number of hidden units is initialized in mirror pairs. For each unit in the first half, every entry of its input weight vector is drawn independently and uniformly from $\{-1,+1\}$, its output weight is drawn uniformly from $\{-1,+1\}$, and its bias is drawn uniformly from the evenly spaced grid in $(-1,1)$. The paired unit in the second half has the same input weight vector and bias and the opposite output weight. Thus the network output is zero on every input at initialization.

```quote
For all $1\leq i\leq r/2$, randomly initialize

$$w_{i}^{(0)}\sim\mathsf{Unif}({+1,-1}^{n}),a_{i}^{(0)}\sim\mathsf{Unif}({+1,-1}),b_{i}^{(0)}\sim\mathsf{Unif}({-1+1/c,-1+2/c,...,1-1/c})$$

[...]

For all $r/2<i\leq r$, initialize

$$w_{i}^{(0)}=w_{i-r/2}^{(0)},a_{i}^{(0)}=-a_{i-r/2}^{(0)},b_{i}^{(0)}=b_{i-r/2}^{(0)}$$

Key properties of this initialization scheme are: (1) It is unbiased, since the model output is 0 on all inputs at initialization, and (2) Biases $b$ are set such that they enable computing parity linearly once we have the correct coordinates identified.
```

> [!notation]
> - $c$ — the number of coordinates of the core feature.

## Remarks

- The source notes that this initialization follows the scheme of its reference [5] and that it enables computing parity linearly once the relevant coordinates are identified.
- The bias grid has spacing $1/c$ and depends only on the number of coordinates of the core feature; the input weights have $n$ entries, where the source's `n` is this wiki's input dimension $d$.
