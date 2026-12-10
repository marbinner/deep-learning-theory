---
type: definition
kind: property
summary: A randomized algorithm is (epsilon, delta)-differentially private when adding or removing one example changes the probability of any output by at most a factor and an additive failure term.
axis: algorithm
source: "[[abadi2016deep]]"
locator: "Definition 1"
review: draft
---

A randomized algorithm $\mathcal{A}$ is **$(\varepsilon,\delta)$-differentially private** if for every two training samples $S$ and $S'$ that differ in one example, and every set $E$ of outputs,

$$\mathbb{P}\bigl[\mathcal{A}(S) \in E\bigr] \le \mathrm{e}^{\varepsilon} \, \mathbb{P}\bigl[\mathcal{A}(S') \in E\bigr] + \delta .$$

The parameter $\varepsilon$ bounds the multiplicative change in the probability of any output when one example is added or removed, and $\delta$ bounds the probability with which that guarantee may fail.

```quote
A randomized mechanism $\mathcal{M}\colon\mathcal{D}\rightarrow\mathcal{R}$ with domain $\mathcal{D}$ and range $\mathcal{R}$ satisfies $(\varepsilon,\delta)$-differential privacy if for any two adjacent inputs $d,d^{\prime}\in\mathcal{D}$ and for any subset of outputs $S\subseteq\mathcal{R}$ it holds that

$$\Pr[\mathcal{M}(d)\in S]\leq e^{\varepsilon}\Pr[\mathcal{M}(d^{\prime})\in S]+\delta.$$
```

> [!notation]
> - $\mathcal{A}$ — a learning algorithm: a model together with a training procedure.
> - $\varepsilon$ — the privacy parameter: the bound on the multiplicative change in the probability of an output.
> - $\delta$ — the failure probability: the additive amount by which the multiplicative guarantee may be violated.
> - $E$ — a set of outputs of the algorithm.

## Remarks

- The source writes the mechanism `M` and its domain and range `D` and `R`, and adjacent inputs `d` and `d'`; the wiki writes the algorithm $\mathcal{A}$ and the two training samples $S$ and $S'$, which differ in one example. Two samples that differ in one example are called adjacent in the source: one image-label pair is present in one and absent from the other.
- The case $\delta = 0$ is called pure $\varepsilon$-differential privacy. The source says that the additive term allows plain $\varepsilon$-differential privacy to be broken with probability $\delta$, which should be smaller than $1/n$.
- The definition is a property of the algorithm alone, so it is a condition on the `algorithm` part of the setup: a statement that holds for a differentially private algorithm assumes this note.
- The guarantee composes: a sequence of differentially private steps is differentially private for a privacy parameter that grows with the number of steps. The source's moments accountant computes that growth for its training procedure.
