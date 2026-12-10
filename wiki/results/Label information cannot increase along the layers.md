---
type: result
summary: In a feed-forward network whose layers form a Markov chain, the mutual information between a layer and the label cannot be larger than that of any earlier layer.
rigor: proved
kind: theorem
provenance: published
source: "[[tishby2015deep]]"
locator: "Section III-A, Eq. (4)"
uses: ["[[Information bottleneck objective]]", "[[Mutual information]]"]
independent-of: ["data", "target", "initialization", "objective", "algorithm", "regime"]
models: []
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Information bottleneck]]"]
review: draft
---

Let a feed-forward network have layers $Z_1, \dots, Z_L$ that form the Markov chain

$$Y \to A \to Z_1 \to \cdots \to Z_L \to \hat Y$$

from the label $Y$ through the input $A$ and the layers to the prediction $\hat Y$, as in the [[Information bottleneck objective|information bottleneck]] setting. Then for all $1 \le j \le i \le L$,

$$\mathrm{I}(Y;Z_j) \ge \mathrm{I}(Y;Z_i),$$

so the information about the label that a layer loses cannot be recovered by a later layer.

```quote
As depicted in figure 1, each layer in a DNN processes inputs only from the previous layer, which means that the network layers form a Markov chain. An immediate consequence of the DPI is that information about $Y$ that is lost in one layer cannot be recovered in higher layers. Namely, for any $i\geq j$ it holds that $$I\left(Y;X\right)\geq I\left(Y;\mathbf{h}_{j}\right)\geq I\left(Y;\mathbf{h}_{i}\right)\geq I\left(Y;\hat{Y}\right)~.$$
```

## Proof

In the source, as an immediate consequence of the data processing inequality applied to the Markov chain of the layers. The source writes the chain from the input to the output; the same argument applies to every pair of layers.

## Remarks

- The same data processing inequality applied to the chain gives $\mathrm{H}(A) \ge \mathrm{I}(A;Z_1) \ge \cdots \ge \mathrm{I}(A;Z_L)$; the source itself states only the chain for the label, Eq. (4). This note keeps that inequality, which is the one the information bottleneck bound uses.
- The inequality holds for any data distribution, target, initialization, objective and algorithm; it needs only that each layer reads the previous one and nothing else.
- The source's symbols are `X`, `Y`, `\mathbf{h}_{j}` and `\hat{Y}`; this note writes $A$, $Y$, $Z_j$ and $\hat Y$.