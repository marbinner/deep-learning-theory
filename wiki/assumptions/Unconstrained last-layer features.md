---
type: assumption
summary: The last-layer feature of every training example is a free variable, optimized jointly with the last-layer classifier.
axis: architecture
source: "[[mixon2022neural]]"
locator: "Section 2"
models: ["[[Unconstrained features model]]"]
review: draft
---

For every training example $i$ in class $c$, the last-layer feature $h_{i,c} \in \mathbb{R}^m$ is a free variable. Training minimizes the empirical loss over the features, the last-layer weights $W^{(L)} \in \mathbb{R}^{C \times m}$ and the bias $b^{(L)} \in \mathbb{R}^C$ jointly, possibly with a penalty on the weights. Nothing restricts the features except their dimension, so the layers below the last one are replaced by one variable per training example.

> [!notation]
> - $C$ — the number of classes.
> - $c$ — the index of a class.
> - $h$ — a last-layer feature vector.

## Remarks

This is the unconstrained features model of [[mixon2022neural]], also called the layer-peeled model when the penalty is written as a constraint ([[fang2021exploring]]). [[zhu2021geometric]] use the same free features with the cross-entropy loss and weight decay. The assumption replaces the lower layers by a variable per example; it does not say that a trained network can produce an arbitrary set of features, and no result that assumes it describes the layers below the last one.
