---
type: assumption
summary: The last-layer features and classifier are the variables, with average squared-norm constraints in place of weight decay.
axis: [architecture, objective]
source: "[[fang2021exploring]]"
locator: "Section 2, Eq. (7)"
assumes: ["[[Unconstrained last-layer features]]"]
review: draft
---

The last-layer feature $h_{i,c} \in \mathbb{R}^m$ of every training example and the last-layer weights $W^{(L)} \in \mathbb{R}^{C \times m}$ are the variables of training, as in the [[Unconstrained last-layer features|unconstrained last-layer features]], but the penalty is replaced by two constraints: the average squared norm of the classifier rows is at most $E$, and the average squared norm of the features, averaging over examples within each class and then over classes, is at most $F$. The training objective is the average loss over the training examples. The bias is omitted.

> [!notation]
> - $E$ — the bound on the average squared norm of the classifier rows.
> - $F$ — the bound on the average squared norm of the features.
> - $N$ — the number of training examples in a class.

## Remarks

[[fang2021exploring]] derive the model from a network with weight decay by a Lagrangian argument and an approximation of the range of the lower layers. The name is theirs. The model differs from the [[Unconstrained last-layer features|unconstrained last-layer features]] in the form of the regularization and in allowing class sizes to differ.
