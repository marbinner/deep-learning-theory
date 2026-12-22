---
type: assumption
summary: "The context window of the language model is much longer than the largest distance at which the training data show a correlation between tokens, and model size and training time do not limit the loss."
axis: [regime, architecture]
source: "[[cagnetta2026deriving]]"
locator: "Sections 1.1 and 3, Eq. (5)"
review: draft
---

The length of the context window is much larger than the prediction horizon that the training set of $n$ tokens allows, and the model is large enough and trained well enough that only the amount of data limits its loss.

```quote
When the maximal context length satisfies $T\gg n^{*}(P)$ (otherwise the loss is limited by the maximal context), we decompose the loss as [...] Thus, our empirics operate in a setting in which model size and compute do not constrain performance but data amount does
```
