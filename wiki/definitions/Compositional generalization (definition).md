---
type: definition
kind: property
aliases: [Compositional generalisation]
summary: A learner generalizes compositionally when it handles test examples built by combining parts that it saw in training only in other combinations.
source: "[[keysers2020measuring]]"
locator: "Section 1"
review: draft
---

**Compositional generalization** is the property of a learner that, having been trained on examples of a task in which a set of parts occur, performs on test examples that combine those parts in ways absent from the training data. The parts are the units that the task is generated from — the words of a command and the rules that combine them, or the atoms of a formal grammar and the compounds built from them — and the property is measured by comparing the distribution of parts with the distribution of their combinations in the training and test sets. It says nothing about test examples whose parts did not occur in training: those are a different question, and a model that fails on them is not failing at composition.

```quote
In the context of learning from a set of training examples, we can observe compositionality as compositional generalization, which we take to mean the ability to systematically generalize to composed test examples of a certain distribution after being exposed to the necessary components during training on a different distribution.
```

## Remarks

- The definition is relative to a split of one dataset into a training and a test set, so a model has the property on one split and not on another. [[keysers2020measuring]] make this precise with two divergences: a good test of the property keeps the divergence of the parts small and makes the divergence of their combinations as large as possible (Section 2.1).
- A split by the length of the input or of the output also changes the distribution of combinations, but it changes other things as well; [[keysers2020measuring]] measure both and report that the divergence of the combinations predicts accuracy better than the length ratios do (Section 5.2).
- The property is about a trained model, not about an architecture. A transformer or a recurrent network computes some function once its weights are fixed, and whether training finds a function with the property is a separate question, as it is for [[Length generalization (definition)|length generalization]].
- The property is the subject of the article [[Compositional generalization]]. It is not the same as the approximation of a compositional target function by a deep network, which is the subject of [[Compositional functions]]: there the target is a composition, and here the training distribution is one.
