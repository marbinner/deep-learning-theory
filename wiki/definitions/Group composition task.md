---
type: definition
kind: object
axis: [data, target]
summary: "The task of predicting the product of two elements of a finite group from the two elements."
source: "[[chughtai2023toy]]"
locator: "Section 3.1, Task Description"
review: draft
---

The **group composition task** on a finite group $G$ is the task whose input is an ordered pair $(a,h)$ of elements of $G$ and whose target is their product $ah$. The model reads the pair and predicts the group element that is the product, over a training set of input pairs and their products.

```quote
We train models to perform group composition on finite groups $G$ of order $|G|=n$. The input to the model is an ordered pair $(a,b)$ with $a,b\in G$ and we train to predict the group element $c=ab$.
```

> [!notation]
> - $G$ — a finite group.
> - $a$ — the first element of the pair whose product is to be predicted.
> - $h$ — the second element of the pair.

## Remarks

- The source writes the two elements as `a` and `b`, their product as `c`, and the order of the group as `n`, which is the number of training examples in this wiki's notation; this note writes the elements as $a$ and $h$, the product as $ah$, and the order as $\lvert G\rvert$.
- The source trains on a subset of the multiplication table: $40\%$ of all $\lvert G\rvert^{2}$ input pairs in its mainline experiment, and tests on the pairs it did not train on (Appendix C). The fraction is a property of the experiment, not of the task.
- The task fixes both the input distribution and the target, because the input is a pair of group elements and the target is determined by them; the note names both parts of the setup.