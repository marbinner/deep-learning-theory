---
type: assumption
summary: The fixed random feedback matrix F has full column rank and satisfies F^+ F = I.
axis: algorithm
source: "[[lillicrap2014random]]"
locator: "Supplementary Information, notes after Theorem 1"
review: draft
---

The fixed random feedback matrix $F$ has at least as many rows as columns and has linearly independent columns, so that its Moore-Penrose pseudoinverse $F^{+}$ satisfies $F^{+}F = I$. The source notes that this holds with probability $1$ when the entries of $F$ are drawn uniformly at random.

> [!notation]
> - $F$ — the fixed random feedback matrix.

```quote
Some notes on the conditions of the theorem.
Here and throughout $B^{+}$ denotes denotes the Moore-Penrose pseudoinverse of $B$, hereafter referred to simply as the pseudoinverse.
The condition $B^{+}B=I$ holds when the columns of $B$ are linearly independent, and $B$ has at least as many rows as columns, i.e. $n_{o}\leq n_{h}$.
Note that if the elements of $B$ are choosen uniformly at random then the columns of $B$ will be linearly independent with probability 1.
The condition $C=0$ is met when $AA^{T}=BW+W^{T}B^{T}$.
While there are many initializations of $W$, $A$ and $B$ which satisfy this condition, the only way to ensure that the $C=0$ condition is satisfied for all possible $B$ is for $W$ and $A$ to be initialized as zero matrices.
```

## Remarks

The source writes the feedback matrix as `B`; this wiki writes it $F$. The condition is part of the setting of [[Feedback alignment drives the error of a linear network to zero]].
