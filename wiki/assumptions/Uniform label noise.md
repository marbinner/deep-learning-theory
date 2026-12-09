---
type: assumption
aliases: [Label noise]
summary: Each training label is replaced, with a fixed probability and once for the whole of training, by a label drawn uniformly from the other classes.
axis: target
source: "[[nakkiran2021deep]]"
locator: "Section 4, Label Noise"
review: draft
---

Each training example keeps its correct label with a fixed probability, and otherwise gets a label drawn uniformly from the incorrect ones. The probability of an incorrect label is the **noise level**. The labels are drawn once, before training, and stay the same in every epoch.

```quote
In our experiments, label noise of probability $p$ refers to training on a samples which have the correct label with probability $(1-p)$, and a uniformly random incorrect label otherwise (label noise is sampled only once and not per epoch).
```

## Remarks

- The source writes the noise level as `p`.
- [[zhang2017understanding]] replace a label, with a given probability, by one drawn uniformly from all the classes, the correct one included. With ten classes such a label is the correct one a tenth of the time, so a corruption level in their sense is a noise level of nine tenths of it.
- The noise is in the training labels. The source plots the test error on clean labels in all its figures but the first, and notes that the test error on noisy labels is a linear rescaling of it.
