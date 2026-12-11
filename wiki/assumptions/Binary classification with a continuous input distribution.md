---
type: assumption
summary: The task is binary classification and the inputs come from a distribution that is absolutely continuous with respect to Lebesgue measure.
axis: [data, target]
source: "[[ayed2023data]]"
locator: "Section 3.3"
review: draft
---

The task is binary classification: an example is an input $x \in \mathcal{X}$ and a label $y \in \{0, 1\}$. The input space $\mathcal{X} \subset \mathbb{R}^{d}$ is compact and has no isolated points. The input distribution is continuous, that is absolutely continuous with respect to Lebesgue measure on $\mathcal{X}$, and the probability that the label is one given the input is upper semi-continuous.

```quote
In this section, we focus our attention on binary classification problems. The predictions and labels are in $\mathcal{Y}=[0,1]$. Denote $\mathcal{P}_{B}$ the set of probability distributions on $\mathcal{X}\times\{0,1\}$, such that the marginal distribution on the input space $\mathcal{X}$ is continuous (absolutely continuous with respect to the Lebesgue measure on $\mathcal{X}$) and for which

$$p_{\pi}:x\mapsto\mathbb{P}_{\pi}(Y=1|X=x)$$

is upper semi-continuous for any $\pi\in\mathcal{P}_{B}$.
```

## Remarks

- The label set is written $\{0, 1\}$ in the source and not $\{-1, 1\}$. The two are the same task up to a relabelling.
- The source also assumes that $\mathcal{X}$ is compact and has no isolated points (Section 2.1). The proofs use compactness: the proof of Theorem 1 applies Urysohn's lemma to closed disjoint subsets of $\mathcal{X}$, and the lemma that it invokes uses that $\mathcal{X}$ is compact.
