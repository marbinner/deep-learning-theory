---
type: assumption
summary: Every training label is a real number and the model predicts a real number, so training is regression.
axis: target
source: "[[damian2021label]]"
locator: "Section 2.1"
review: draft
---

Each training label $y_i$ is a real number, and the model maps every input to a real number. Training is therefore regression and not classification. The source proves this setting as Theorem 1 and treats classification separately in Theorem 2, under a different loss.

```quote
We focus on the regression setting (see Appendix E for the extension to the classification setting). Let $\{(x_{i},y_{i})\}_{i\in[n]}$ be $n$ datapoints with $x_{i}\in\mathcal{D}$ and $y_{i}\in\mathbb{R}$.
```

## Remarks

- The condition fixes the kind of label but not the values: it says nothing about the distribution of the labels or about the target function.
- [[Randomized label flipping]] is the target condition of the classification experiment on CIFAR-10, a different condition on the same part of the setup; the regression theorem does not use it.
- The classification extension is Theorem 2, with the smoothed loss of Assumption 4; this note is the target condition of the regression theorem only.
- In this setting the source defines the per-example loss as $\ell_i(\theta) = \frac{1}{2}(f_i(\theta)-y_i)^2$ (Section 2.1), the squared loss of a real-valued label.