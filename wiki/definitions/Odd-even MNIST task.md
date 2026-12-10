---
type: definition
kind: object
summary: A binary classification task on MNIST whose label says whether the digit in the image is odd or even.
axis: [data, target]
source: "[[shan2021theory]]"
locator: "Section 3"
review: draft
---

The **odd-even MNIST task** is a binary classification task whose inputs are MNIST images of handwritten digits and whose label is one of two classes: the odd digits and the even digits.

```quote
As a simple demonstration of this phenomenon, we trained MLPs with two hidden layers with 500 hidden ReLU units per layer to do odd-even binary classification of MNIST dataset.
```

## Remarks

- The source does not say how many images the subset has; the 1000-example run of Appendix E.2 has 10-hot targets, so it is a 10-class run and not this task.
- The task is a binary grouping of the ten MNIST classes, like the [[Binary MNIST task]], but with a different grouping: odd against even, where that task is the digits 0 to 4 against 5 to 9.
