---
type: result
summary: A multi-layer classifier whose point prediction is correct on every training input cannot show a strict trade-off between compression and prediction across its layers.
rigor: proved
kind: proposition
provenance: published
source: "[[kolchinsky2019caveats]]"
locator: "Section 6"
assumes: ["[[The label is a deterministic function of the input]]", "[[Interpolation of the training data]]"]
uses: ["[[Information bottleneck objective]]", "[[Mutual information]]", "[[Entropy of a random variable]]"]
independent-of: ["objective", "algorithm", "initialization", "regime"]
models: []
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Information bottleneck]]"]
review: draft
---

Let a classifier have $k$ hidden layers $Z_1, \dots, Z_k$ that form the Markov chain

$$Y \to A \to Z_1 \to \cdots \to Z_k \to \hat Y \to \tilde Y$$

from the label $Y$ through the input $A$, the layers and the prediction $\hat Y$ to the point prediction $\tilde Y$, the class with the largest predicted probability at the last layer, and suppose that $\mathbb{P}(\tilde Y = Y) = 1$ on the training distribution. Then for all $1 \le i < j \le k$,

$$\mathrm{I}(Y;Z_i) \ge \mathrm{I}(Y;Z_j), \qquad \mathrm{I}(A;Z_i) \ge \mathrm{I}(A;Z_j),$$

and, because a classifier whose point prediction is always correct has $\mathrm{I}(Y;Z_k) = \mathrm{H}(Y)$, every layer carries $\mathrm{I}(Y;Z_i) = \mathrm{H}(Y)$ about the label. The layers can therefore differ in how much information about the input they retain, but not in how much they carry about the label: they cannot show a strict trade-off between compression and prediction.

```quote
Suppose that a classifier achieves 0 probability of error (i.e., classifies every input correctly) on training data. This event, which can only occur when $Y$ is a deterministic function of $X$, is in fact commonly observed in real-world deep neural networks (Zhang et al., 2017). In such cases, we show that while latter layers may have better compression than earlier layers, they cannot have worse prediction than earlier layers. Therefore, different layers can only demonstrate a weak trade-off between compression and prediction.
```

> [!notation]
> - $\tilde Y$ — the point prediction: the class with the largest predicted probability at the last layer.

## Proof

In the source, Section 6. The Markov chain gives $\mathrm{I}(Y;Z_i) \ge \mathrm{I}(Y;Z_j)$ and $\mathrm{I}(A;Z_i) \ge \mathrm{I}(A;Z_j)$ by the data processing inequality. Fano's inequality applied to the chain $Y - Z_k - \tilde Y$ bounds the conditional entropy of the label given the last layer by a function of the probability of error $\mathbb{P}(Y \ne \tilde Y)$, which vanishes at zero point-prediction error, so $\mathrm{I}(Y;Z_k) = \mathrm{H}(Y)$; the monotonicity then forces every earlier layer to the same value.

## Remarks

- The source writes the input `X`, the label `Y` and the layers `T_{1},\dots,T_{k}`; this note writes $A$, $Y$ and $Z_i$.
- The result does not say that compression cannot happen. It says that if every training input is classified correctly, a layer cannot gain compression at the cost of information about the label; later layers may still be more compressed than earlier ones.
- The result concerns the training distribution. The source notes that the same argument holds on held-out data if the information measures are evaluated on that data (Section 6).