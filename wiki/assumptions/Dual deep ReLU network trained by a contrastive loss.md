---
type: assumption
aliases: [Dual deep ReLU network, Dual network]
summary: A pair of deep ReLU networks with tied weights, each mapping an input to an embedding, the architecture SimCLR trains.
axis: architecture
source: "[[tian2021understanding]]"
locator: "Section 3"
review: draft
---

A **dual deep ReLU network** is a pair of deep ReLU networks, each with its own number of layers, that map an input to an embedding; in the setting of the source the two networks have tied weights, one pair of weights serving both branches, and the loss is a contrastive loss of the two embeddings.

```quote
As seen above, the (dis)similarity of representations between a pair of dual networks plays a key role in both SSL and SL. We thus consider minimizing a simple measure of dissimilarity, the squared $\ell_{2}$ distance $r:=\frac{1}{2}\|{\bm{f}}_{1,L}-{\bm{f}}_{2,L}\|^{2}$ between the final outputs ${\bm{f}}_{1,L}$ and ${\bm{f}}_{2,L}$ of two multi-layer ReLU networks with weights $\mathcal{W}_{1}$ and $\mathcal{W}_{2}$ and inputs ${\bm{x}}_{1}$ and ${\bm{x}}_{2}$.
```

## Remarks

- The source's Theorem 3 is stated for the simple contrastive loss; Theorem 4 of the source extends the form of the update to the triplet and InfoNCE losses, with a residue term that is zero for the simple loss.
- The source writes the weights of the two networks as `\mathcal{W}_{1}` and `\mathcal{W}_{2}` and each layer's weight as `W_{l}`; this wiki writes one network's layer weights $W^{(l)}$, because tied weights make the two networks one. The number of layers $L$ of the source, which is reserved in this wiki, is not written as a symbol here.
- The source contrasts this architecture with the single linear layer of the [[Linear contrastive embedding model]], which admits an exact update matrix but no feature emergence, and with the [[Two-layer linear contrastive embedding model]], which shows implicit regularization but stays linear.
