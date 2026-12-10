---
type: definition
kind: object
summary: The binary classification of the Ionosphere dataset, a small non-image dataset used with 301 training examples and 50 test examples.
axis: [data, target]
source: "[[mingard2021sgd]]"
locator: "Section 3.2 and Section 4.5"
review: draft
---

**Ionosphere classification** is the binary classification of the Ionosphere dataset, a small non-image dataset. The experiments of [[mingard2021sgd]] use a training set of 301 examples and a test set of 50, and a fully connected network with three hidden layers of width 256.

```quote
As another non-image classification example, we use the small non-image Ionosphere dataset (with a training set of size 301), using an FCN with 3 hidden layers of width 256. [...] we only consider binary classification tasks
```

## Remarks

- The source counts the task among its binary classification tasks; the labels are the two classes of the dataset.
- The task fixes both the data and the target, because the labels are part of the dataset.
