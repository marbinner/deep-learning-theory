---
type: definition
kind: object
axis: architecture
summary: A two-layer attention model with one head per layer in which only two blocks are trained. The first layer attends by position alone, the second compares the last token with what the first layer has copied.
source: "[[nichani2024transformers]]"
locator: "Section 3.3, Lemma 1, Eq. (17)"
implies: ["[[Disentangled transformer]]"]
architectures: ["[[Transformers]]"]
review: draft
---

Take a [[Disentangled transformer|disentangled transformer]] with two layers and one head in each, for sequences $z_1,\dots,z_T$ over an alphabet of $q$ symbols. Fix the readout, and fix all other weights at zero except for two blocks.

- The **position matrix** $A^{(1)}\in\mathbb R^{T\times T}$ sets the first layer. Position $i$ attends to position $j\le i$ with the weight $a_{ij}$, whatever the tokens are:

$$a_{ij}=\frac{\exp A^{(1)}_{ij}}{\sum_{j'\le i}\exp A^{(1)}_{ij'}} .$$

- The **token matrix** $A^{(2)}\in\mathbb R^{q\times q}$ sets the second layer. The last position compares its own token $z_T$ with the tokens that position $i$ has collected, and gives position $i$ the score

$$u_i=\sum_{j\le i}a_{ij}\,A^{(2)}_{z_T z_j} .$$

The predicted probability of a symbol is the total weight, after a softmax over the scores $u_1,\dots,u_T$, of the positions that hold this symbol.

```quote
Motivated by the sparsity pattern in Figure 2 and Section 3.2, we consider training a simplified two-layer transformer architecture where the sparsity in Section 3.2 is fixed, and only $A^{(1)}$ and $A^{(2)}$ are trained.
```

> [!notation]
> - $T$ — the length of the input sequence.
> - $q$ — the number of symbols in the alphabet.
> - $z_i$ — the token at position $i$.
> - $A^{(1)}$ — the position matrix, the trained matrix of the first attention layer. $A^{(2)}$ is the token matrix, the trained matrix of the second.
> - $a_{ij}$ — the weight with which position $i$ attends to position $j$ in the first layer.
> - $u_i$ — the score that the last position gives to position $i$ in the second layer.

## Remarks

- **What it can do.** If every position attends to its parent in a causal tree and $A^{(2)}$ is a large multiple of the identity, the second layer picks out the positions whose parent holds the symbol $z_T$. The prediction is then the empirical distribution of what followed $z_T$ in the context (Construction 1). When the parent is the previous position, the two layers are a [[Previous token head|previous-token head]] and an [[Induction head|induction head]].
- **Where the fixed zeros come from.** In the experiments of the source all weights are trained, and all blocks but these two and one in the readout stay small (Section 3.1, Figure 2).
- The position matrix has one free entry for each pair of positions, so nothing in the model says that the parent of a position should lie at a fixed distance.
