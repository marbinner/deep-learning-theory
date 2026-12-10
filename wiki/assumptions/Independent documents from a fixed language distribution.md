---
type: assumption
summary: The world is a distribution over language distributions, one of which is drawn and held fixed, and the training documents are independent draws from it.
axis: data
source: "[[kalai2024calibrated]]"
locator: "Section 4"
review: draft
---

The world is a distribution over language distributions: it draws one language distribution over documents and does not change it. The $n$ training documents are drawn independently from that language distribution, so each is a fresh draw from the same distribution, and the fact distribution $\rho$ of [[Semantic calibration of a language model]] is the distribution of the factoid of one such draw.

```quote
The world is assumed to contain randomness, which is modeled by a distribution $D_{\text{world}}\in\Delta(\Delta(X))$ over language (document) distributions $D_{L}\sim D_{\text{world}}$. [...] The training data consists of $n$ documents ${\bf x}_{\mathrm{train}}\sim D_{L}^{\times n}$ sampled independently from this distribution. [...] This model requires a static world that does not change.
```

## Remarks

- The source says that real-world distributions are non-stationary and dynamic, and that real-world training data contains duplicates and is not i.i.d.; the condition is what makes the model lose no generality for a lower bound, since hallucination occurs even in this ideal case.
- This is the sampling condition of the model, and it is separate from [[One factoid per document]] and from [[Training data contains only facts]], which are about what each document carries.
