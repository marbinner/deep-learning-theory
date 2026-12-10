---
type: definition
kind: property
summary: A randomized algorithm is (epsilon, delta)-differentially label-private for predictions when changing one label moves the predicted label distribution at any fixed input by at most a factor and a failure term.
axis: algorithm
source: "[[feldman2020does]]"
locator: "Definition 4.7"
review: draft
---

A randomized algorithm $\mathcal{A}$ that outputs a predictor $h$ is **$(\varepsilon,\delta)$-differentially label-private for predictions** if for every input $x$, every two training samples $S$ and $S'$ that differ in the label of one example, and every set $Y'$ of labels,

$$\mathbb{P}_{h \sim \mathcal{A}(S)}\bigl[h(x) \in Y'\bigr] \le \mathrm{e}^{\varepsilon} \, \mathbb{P}_{h \sim \mathcal{A}(S')}\bigl[h(x) \in Y'\bigr] + \delta .$$

The guarantee is weaker than [[Differential privacy (definition)|differential privacy]]: it protects only the label of one example, and only through the prediction at a single input, not through the whole output of the algorithm.

```quote
Let ${\mathcal{A}}$ be an algorithm that given a dataset $S\in(X\times Y)^{n}$ outputs a random predictor $h\colon X\to Y$. We say that ${\mathcal{A}}$ is $(\epsilon,\delta)$-differentially label-private prediction algorithm if for every $x\in X$ and datasets $S$ that only differ in a label of a single element we have for any subset of labels $Y^{\prime}$,

$$\mathop{\mathbf{Pr}}_{h\sim{\mathcal{A}}(S)}[h(x)\in Y^{\prime}]\leq e^{\epsilon}\cdot\mathop{\mathbf{Pr}}_{h\sim{\mathcal{A}}(S^{\prime})}[h(x)\in Y^{\prime}]+\delta.$$
```

> [!notation]
> - $h$ — the predictor that the learning algorithm outputs.
> - $\varepsilon$ — the privacy parameter: the bound on the multiplicative change in the probability of an output.
> - $\delta$ — the failure probability: the additive amount by which the multiplicative guarantee may be violated.
> - $Y'$ — a set of labels.

## Remarks

- The source writes the algorithm $\mathcal{A}$, the predictor $h$ and the datasets $S$ and $S'$ as here; it writes the privacy parameters `\epsilon` and `\delta`, and the wiki writes $\varepsilon$ and $\delta$.
- The two samples differ in the label of one example, so the definition is about the label alone and not about the input. Differential privacy over the whole output implies this property, and this property is what the source's bound on memorization needs.
- It is a property of the algorithm, so it is a condition on the `algorithm` part of the setup.
