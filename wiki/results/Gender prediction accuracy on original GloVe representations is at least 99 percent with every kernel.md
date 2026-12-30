---
type: result
aliases: ["Gender prediction accuracy on original GloVe representations is above 99 percent with every kernel"]
summary: On GloVe word vectors, gender prediction accuracy is at least 99% for every kernel before erasure and reaches 98% after linear erasure.
rigor: empirical
provenance: published
source: "[[ravfogel2022kernelized]]"
locator: "Sections 1 and 5, Table 2"
assumes: ["[[Gender-labelled word representations]]", "[[Kernel SVM and MLP adversaries]]"]
unreported: [initialization, objective, regime]
about: ["[[Concept erasure]]"]
review: draft
---

On the original gender-labelled GloVe vectors, every kernel tested, including the linear kernel, predicts the binary labels with at least 99% accuracy. After linear erasure, the polynomial kernel still achieves 98% accuracy. A linear edit can therefore leave information that a nonlinear classifier recovers.

```quote
gender prediction accuracy on the original representations, prior to any intervention, is at least 99% with every kernel, including the linear kernel. [...] and still with up to 98% accuracy after a linear erasure function $r(\cdot)$ has been applied.
```

## Method

The authors normalize static GloVe vectors to unit norm and use binary labels indicating a male or female association (Section 4). Section 5 gives the baseline before erasure. Table 2 averages over settings of the eraser while holding the adversary’s hyperparameters fixed. The row for linear erasure gives 98% for the polynomial classifier and 54% for the linear classifier.

## Remarks

- High accuracy on the original vectors does not establish perfect linear separability.
- The separate evaluation on BERT biography representations measures profession prediction (Section 6.2).
