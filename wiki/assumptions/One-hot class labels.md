---
type: assumption
summary: "Every training label is one-hot: its vector has one entry equal to one and the others zero."
axis: target
source: "[[jacot2024wide]]"
locator: "Section 3"
review: draft
---

Every training example is assigned a single class, encoded as a one-hot vector: the label matrix $Y$ has one column per example and its columns are elements of the canonical basis (in the source's wording, rows), so exactly one entry in each column is one and the others are zero.

```quote
where the output dimension $K$ corresponds to the number of classes and $N$ is the number of samples. We consider a one-hot encoding, i.e., the rows of $Y$ are elements of the canonical basis.
```

> [!notation]
> - $Y$ — the matrix of one-hot class labels, with one column per training example.
> - $C$ — the number of classes.

## Remarks

- The source writes the number of classes as `K` and the number of training examples as `N`; this note uses the wiki's symbols $C$ and $n$.
- Both [[jacot2024wide]] and [[sukenik2025neural]] state their results for one-hot class labels.
