---
type: definition
kind: object
summary: "A change to the training images or output labels during early training that leaves the low-level statistics of the images intact, such as a vertical flip of the images or a permutation of the labels."
axis: [data, target]
source: "[[achille2017critical]]"
locator: "Section 2 and Figure 2"
review: draft
---

A **high-level deficit in image classification training** is a change applied to the training data or to the labels during the early epochs of training that leaves the low-level statistics of the images intact. The source tries two such deficits on CIFAR-10: a vertical flip of the training images and a random permutation of the output labels. In both, the test set and its labels stay those of the uncorrupted task, and training continues on the uncorrupted data after the deficit is removed.

```quote
When the deficit only affects high-level features (vertical flip of the image) or the last layer of the CNN (label permutation), the network does not exhibit critical periods (test accuracy remains largely flat).
```

## Remarks

- The source contrasts these deficits with a blur deficit, which destroys small-scale details of the image, and a white-noise deficit, which replaces the image by noise (Section 2 and Figure 2 of [[achille2017critical]]).
- The condition covers two alternatives, one on the data and one on the target; a run meets it by applying either of them early in training.
