---
type: assumption
summary: The error of a hypothesis on a domain is the expected absolute difference between its prediction and the domain's labeling function, the 0-1 disagreement error when labels are binary.
axis: objective
source: "[[Ben-David et al. 2010]]"
locator: "Section 3"
uses: ["[[Source and target domains]]"]
review: draft
---

On a domain with input distribution $\mathcal{D}$ and labeling function $g$, the error of a hypothesis $h$ is the expected absolute difference between its prediction and the labeling function, $R(h) = \mathbb{E}_{x \sim \mathcal{D}}\lvert h(x) - g(x) \rvert$. When the labeling function takes values in $\{0, 1\}$, this is the probability that $h$ disagrees with the label, that is, the 0-1 loss of binary classification.

```quote
The probability according to the distribution $D_S$ that a hypothesis $h$ disagrees with a labeling function $f$ (which can also be a hypothesis) is defined as $\epsilon_S(h, f) = \mathbb{E}_{x \sim D_S}\bigl[|h(x) - f(x)|\bigr]$. [...] We use the parallel notation $\epsilon_T(h, f)$, $\epsilon_T(h)$, and $\hat{\epsilon}_T(h)$ for the target domain.
```

## Remarks

- The source allows a labeling function to take fractional values in $[0, 1]$, so the absolute difference is the expected 0-1 disagreement with a random label whose probability of being one is the labeling function's value.
- This condition fixes the objective part of the setup for the bounds of [[Ben-David et al. 2010]]; the condition on the data and the target is [[Source and target domains]].
