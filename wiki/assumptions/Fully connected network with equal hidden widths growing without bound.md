---
type: assumption
summary: A fully connected network has equal hidden widths that tend to infinity, with input dimension d and k output units.
axis: [architecture, regime]
source: "[[lucas2021analyzing]]"
locator: "Appendix D.1"
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

The network is a [[Multilayer perceptron|fully connected network]] with layer sizes

$$d \to m \to \ldots \to m \to k ,$$

with every hidden layer of the same width $m$ and $m \to \infty$.

```quote
We assume that the fully-connected network has the following layer sizes $d\rightarrow m\rightarrow\ldots m\rightarrow k$, with $m\rightarrow\infty$.
```

## Remarks

- This is the architecture condition of [[lucas2021analyzing]], Appendix D.1, where the source borrows the setting of Lee et al. (2019).
- The input layer has width $d$ and the output layer has $k$ units.
