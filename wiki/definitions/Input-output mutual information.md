---
type: definition
kind: quantity
summary: The mutual information between the training sample a learning algorithm is given and the hypothesis it returns, the quantity information-theoretic bounds control.
source: "[[xu2017information]]"
locator: "Section 2"
review: draft
---

The **input-output mutual information** of a learning algorithm is the mutual information between its training sample $S$ and its output hypothesis $f$,

$$\mathrm{I}(S; f) = \operatorname{KL}\bigl( P_{S,f} \,\Vert\, P_S \otimes P_f \bigr),$$

where $P_{S,f}$ is the joint distribution of the sample and the hypothesis the algorithm returns on it, and $P_S \otimes P_f$ is the product of their marginals. It is measured in nats, and it is zero exactly when the output of the algorithm is independent of the sample.

```quote
From an information-theoretic point of view, the dependence between $S$ and $W$ can be naturally measured by the mutual information between them, which prompts the following information-theoretic definition of stability. We say that a learning algorithm is $(\varepsilon,\mu)$-stable in input-output mutual information if, under the data-generating distribution $\mu$, [...] $I(S;W)\leq\varepsilon$.
```

> [!notation]
> - $\mathrm{I}$ — the mutual information between two random variables, in nats.
> - $P_{S,f}$ — the joint distribution of the training sample and the returned hypothesis, with $P_S$ and $P_f$ their marginals.

## Remarks

- The source writes the output hypothesis `W` and the mutual information `I(S;W)`; here it is the hypothesis $f$ and $\mathrm{I}(S; f)$, in the wiki's notation for the model and for the sample. The source calls an algorithm whose input-output mutual information is at most a constant stable in that information, and measures the information in nats.
- The quantity is the mutual information in the sense of the Kullback–Leibler divergence, which is declared in [[General mathematical notation]]; the source states in its Introduction that the input-output mutual information depends on the data distribution, the hypothesis space, the algorithm and potentially the loss at once, unlike the VC dimension or the uniform stability.
- It is the quantity that [[Generalization error is bounded by the input-output mutual information]] bounds the generalization error by; the individual-sample and conditional versions are used in [[Generalization error is bounded by the individual-sample mutual information]] and [[Generalization error is bounded by the conditional mutual information of a supersample]].
