---
type: assumption
summary: The integer label of each image class is unique and fixed across the whole of training, as in a typical supervised dataset.
axis: target
source: "[[chan2022data]]"
locator: "Section 2.1"
review: draft
---

The integer label of each image class is unique and fixed across training, as in a typical supervised dataset: the class always carries the same label, and images are allowed to recur throughout training. The source calls this a major departure from conventional few-shot training, where item-label mappings are completely novel on each episode.

```quote
Images were allowed to recur throughout training, and the integer label for each image class was unique and fixed across training, as in typical supervised datasets. We emphasize that this is a major departure from conventional few-shot training, where item-label mappings are completely novel on each episode, or the items themselves are novel on each episode.
```

## Remarks

- This is the condition that makes the in-context evaluation ambiguous by design: because the labels are fixed across training, an in-context strategy and an in-weights strategy give the same answer on the training data, and the source reads the model's preference between the two as a bias, not as a correct or incorrect choice (Section 4 of [[chan2022data]]).
- The two interventions of [[Dynamic meanings bias a transformer towards in-context learning]] — label multiplicity and within-class variation — weaken this condition: they make the meaning of an item dynamic, while keeping the label fixed within a sequence.
- The in-context evaluation does not hold this condition for its own sequences: the labels of the two classes in a 4-shot 2-way evaluation sequence are re-assigned per sequence ([[Four-shot two-way in-context evaluation]]).
