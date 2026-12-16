---
type: assumption
summary: For the depth-scaling experiment the multilayer perceptron has linear layers of width 1024 without biases.
axis: architecture
source: "[[baydin2022gradients]]"
locator: "Section 5.6"
review: draft
---

The depth-scaling experiment uses a multilayer perceptron whose linear layers all have width $1024$ and no biases, with the number of layers varied from $1$ to $100$.

```quote
In order to investigate whether these results will scale to larger NNs with more layers, we measure runtime cost and memory usage as a function of NN size. In Figure 6 we show the results for the MLP architecture (Section 5.4), where we run experiments with an increasing number of layers in the range $[1,100]$. The linear layers are of size 1,024, with no bias. We use a mini-batch size 64 as before.
```

## Remarks

The source calls the width `1,024` and uses the same architecture for the minibatch-size comparison. The forward-gradient runtime is compared with backpropagation as a function of the number of layers.
