---
type: definition
kind: object
summary: A classification task in which every example carries one of two labels.
axis: target
source: "[[nakkiran2019sgd]]"
locator: "Section 3, Experimental Setup"
review: draft
---

A **binary classification task** is a classification task whose label takes one of two values. The source relabels the training and test sets of MNIST and CIFAR-10 with $\{0, 1\}$ labels, and draws the synthetic task's label as the sign of a function of the input.

```quote
We consider the following binary classification tasks [...] We focus on binary classification because: (1) there is a natural choice for the “simplest” model class (i.e., linear models), and (2) our mutual-information based metrics can be more accurately estimated from samples.
```

## Remarks

The definition fixes the number of labels and no more: the two labels may be a grouping of the classes of a multi-class dataset, as in the paper's binary versions of MNIST and CIFAR-10, or the sign of a real-valued target.
