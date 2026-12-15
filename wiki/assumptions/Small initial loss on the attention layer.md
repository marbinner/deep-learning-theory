---
type: assumption
summary: "The loss at the initialization of an attention layer trained by gradient flow is small enough: bounded above by the minimum over the sequences of a loss that classifies every sequence correctly except one."
axis: initialization
source: "[[sheen2024implicit]]"
locator: "Assumption 3"
uses: ["[[Exponential loss]]"]
review: draft
---

Let the data be a set of sequences with [[Exponential loss|exponential loss]], each sequence having an optimal token whose score under the fixed head is above the common score of its non-optimal tokens ([[Equal non-optimal token scores]]). The **small initial loss** condition holds when the training loss at the initialization of the flow is at most

$$\min_{j\in[n]} \frac{\exp(-\gamma_{j,\mathrm{nopt}}) + \sum_{i\ne j}\exp(-\gamma_{i,\mathrm{opt}})}{n} ,$$

the minimum over the sequences $j$, where $\gamma_{i,\mathrm{opt}}$ is the score of the optimal token of sequence $i$ and $\gamma_{i,\mathrm{nopt}}$ the common score of its non-optimal tokens. The source notes that when the diagonal parameter starts at zero, the condition holds once the gap between the optimal-token score and the non-optimal-token score is large enough.

```quote
The loss at initialization is upper bounded as follows: [...] $\displaystyle\mathcal{L}(\theta(0))\leq\min_{j\in[n]}\left\{\frac{\exp(-\gamma_{j,\mathrm{nopt}})+\sum_{i\neq j}\exp\left(-\gamma_{i,\mathrm{opt}(i)}\right)}{n}\right\}.$
```

## Remarks

- The source says the condition ensures that the initial loss is small enough, and that it is the same kind of condition as the small initial loss used by Ji and Telgarsky (2020) and Lyu and Li (2019) for the directional convergence of gradient flow on homogeneous networks; when the diagonal parameter starts at zero, it holds once the gap between the optimal-token score and the non-optimal-token score is sufficiently large.
- The source writes the loss at the initialization as `$\mathcal{L}(\theta(0))$` and indexes the optimal-token score by the sequence and the optimal token, `$\gamma_{i,\mathrm{opt}(i)}$`, and the common non-optimal score by the sequence alone, `$\gamma_{i,\mathrm{nopt}}$`; this note writes them as $\gamma_{i,\mathrm{opt}}$ and $\gamma_{i,\mathrm{nopt}}$ and leaves the parameters implicit.