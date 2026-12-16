---
type: assumption
axis: initialization
summary: Every entry of the tied weight matrix starts independently from a mean-zero normal distribution with standard deviation of order 1/sqrt(m).
source: "[[lecomte2023causes]]"
locator: "Section 2.1"
review: draft
---

Each entry of the tied weight matrix $A$ of the [[Shallow tied-weight autoencoder with ReLU output and no biases|shallow tied-weight autoencoder]] is initialized independently from a normal distribution with mean $0$ and standard deviation of order $1/\sqrt{m}$, where $m$ is the width of the hidden layer.

```quote
the weights $W_{ik}$ are initialized to i.i.d. normals of mean $0$ and standard deviation $\Theta\mathopen{}\left(1/\sqrt{m}\right)$—so that the encodings $W_{i}\in\mathbb{R}^{m}$ start out with constant length.
```

## Remarks

The source writes the weight matrix as `W`, which this note writes $A$. The source states the standard deviation with the order notation `\Theta(1/\sqrt{m})`; this note writes it in words.
