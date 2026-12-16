---
type: assumption
summary: The training set has c classes whose sample counts are strictly ordered from a frequent head class to a rare tail class, while the test set is balanced.
axis: data
source: "[[wang2022margin]]"
locator: "Section 3.1"
review: draft
---

The training set has $c$ classes with $n_j$ training examples in class $j$, ordered without loss of generality so that

$$n_1>n_2>\cdots>n_c>0,$$

and $n=\sum_{j=1}^{c}n_j$ is the total number of training examples. The source states this condition together with a balanced test distribution; the test-side condition is recorded separately as [[Balanced test distribution]].

```quote
In the popular setting of long-tailed recognition (Kang et al., 2019; Cui et al., 2019; Ren et al., 2020), the training data distribution is imbalanced while the test data distribution is balanced.
More formally, let $\mathcal{D}=\{(\mathbf{x}_{i},y_{i})\}_{i=1}^{n}$ be a training set, where $y_{i}$ denotes the label of data point $\mathbf{x}_{i}$.
Specifically, $n=\sum_{j=1}^{K}n_{j}$ is the total number of training samples, where $n_{j}$ is the number of training samples in class $j$ and $K$ is the number of classes.
We assume $n_{1}>n_{2}>\cdots>n_{K}$ without loss of generality.
```

> [!notation]
> - $c$ — the number of classes.

## Remarks

This condition fixes the ordering of class counts but not their ratios or the shape of the tail; the source varies the imbalance factor across benchmark datasets. It leaves the class-conditional input distributions unrestricted.
