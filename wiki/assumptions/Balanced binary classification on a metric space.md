---
type: assumption
summary: Labels are balanced and inputs follow two class-conditional distributions on a metric space, with an equal prior on each class.
axis: [data, target]
source: "[[pydi2020adversarial]]"
locator: "Theorem 2, Section 3"
review: draft
---

On a metric space $(\mathcal{X}, \rho)$, a **balanced binary classification task** has two class-conditional distributions $p_0$ and $p_1$ on $\mathcal{X}$: an input is drawn from $p_0$ with probability $1/2$ and carries the negative label, or from $p_1$ with probability $1/2$ and carries the positive label.

> [!notation]
> - $p_0$ — the class-conditional distribution of the inputs carrying the negative label.
> - $p_1$ — the class-conditional distribution of the inputs carrying the positive label.
> - $\rho$ — the distance of the metric space $\mathcal{X}$.

```quote
Consider the binary classification setup with ${\cal Y}=\{0,1\}$, where the input $x\in{\cal X}$ is drawn with equal probability from two distributions $p_{0}$ (for label $0$) and $p_{1}$ (for label $0$). [...]
```

## Remarks

- The source writes the label space as $\{0,1\}$ and places the distribution on a metric space; this note relabels the classes by their negative and positive signs, matching the labels $\{-1,1\}$ used by [[bhagoji2019lower]].
- Equal class priors are part of the data distribution here. Statements that use the [[Adversarial transport cost between class conditionals|adversarial transport cost]] do not require the metric to be Euclidean; the metric enters only through the perturbation neighborhoods and the distance between class conditionals.
- [[pydi2020adversarial]] states Theorem 2 for classifiers that are indicators of topologically closed subsets of the metric space, and compares this setup with measurable sets in Section 3.1; [[bhagoji2019lower]] states Theorem 1 for any measurable classifier.
