---
type: definition
kind: object
summary: A binary classification task on MNIST in which the label says whether the image shows a digit from 0 to 4 or from 5 to 9.
axis: [data, target]
source: "[[nakkiran2019sgd]]"
locator: "Appendix B, Dataset description"
review: draft
---

The **binary MNIST task** is a binary classification task whose inputs are MNIST images of handwritten digits and whose label is one of two groups: the digits $0$ to $4$, and the digits $5$ to $9$. The source relabels the training and test sets of MNIST with $\{0, 1\}$ labels according to this grouping.

```quote
Binary MNIST: predict whether the image represents a number from 0 to 4 or from 5 to 9. It admits a linear classifier with accuracy $\approx 87\%$,
```

## Remarks

The source reports that this task admits a linear classifier with accuracy about 87%.
