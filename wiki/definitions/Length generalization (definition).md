---
type: definition
kind: property
aliases: [Length extrapolation]
summary: A sequence model length-generalizes when its performance on inputs longer than those it was trained on stays close to its performance at the training length.
source: "[[kazemnejad2023impact]]"
locator: "Abstract"
review: draft
---

**Length generalization** is the property of a sequence model that, having been trained on inputs no longer than some maximum training length, performs on longer inputs about as well as it performs on inputs of that length. What counts as performing well is the measure of the task: exact-match accuracy on a reasoning task, or perplexity on a language-modelling corpus. A model that degrades as the input grows past the training length does not have the property, and the property says nothing about inputs shorter than that length.

```quote
Length generalization, the ability to generalize from small training context sizes to larger ones, is a critical challenge in the development of Transformer-based language models.
```

## Remarks

- The property is relative to the training length, so the same model may have it for one training length and not for another. It is also relative to the measure: [[kazemnejad2023impact]] notes that perplexity and downstream accuracy do not always rank position methods in the same order.
- The word is used for the behaviour of a trained model, not for a guarantee about the architecture. A transformer computes a function of any input length once its weights are fixed, which is what makes the property possible at all; whether training finds such a function is a separate question.
- The property is the subject of the article [[Length generalization]].
