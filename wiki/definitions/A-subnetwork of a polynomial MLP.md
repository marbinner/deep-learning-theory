---
type: definition
kind: object
summary: "A parameter vector of a polynomial MLP whose layer matrices have vanishing columns entering the removed hidden units."
axis: architecture
source: "[[shahverdi2026learning]]"
locator: "Definition 4"
review: draft
---

Let $A_i \subseteq \{1,\ldots,m_i\}$ be a chosen set of hidden units of layer $i$ for each $i=1,\ldots,L-1$, collect them as $\mathbf{A}=(A_1,\ldots,A_{L-1})$, and set $A_0=A_L=\emptyset$. A parameter vector $\theta$ of a [[Polynomial MLP (definition)|polynomial MLP]] is an **A-subnetwork** if for every $i=1,\ldots,L-1$ and every $j \in A_i$ the $j$-th column of $W^{(i+1)}$ vanishes; it is a **strict A-subnetwork** if in addition the $j$-th row of $W^{(i)}$ vanishes for every $j \in A_i$.

```quote
We also introduce the notion of a subnetwork of an MLP, which will be central in our results. For every $i=1,\ldots,L-1$, let $A_{i}\subseteq\{1,\ldots,d_{i}\}$ and define $\mathbf{A}=(A_{1},A_{2},\ldots,A_{L-1})$.

#### Definition 4 .

A parameter $\mathbf{W}\in\mathcal{W}$ is an $\mathbf{A}$-subnetwork if for every $i=1,\ldots,L-1$ and every $j\in A_{i}$, the $j$-th column of $W_{i+1}$ vanishes. We say that $\mathbf{W}$ is a strict subnetwork if, moreover, the $j$-th row of $W_{i}$ vanishes for $j\in A_{i}$.

For simplicity, we set $A_{0}=A_{L}=\emptyset$, i.e., we do not allow subnetworks obtained by removing input or output neurons.
```

> [!notation]
> - $A_i$ — the chosen subset of hidden units of layer $i$, for $i=1,\ldots,L-1$, with $A_0=A_L=\emptyset$ for the input and output layers.
> - $\mathbf{A}$ — the tuple $(A_1,\ldots,A_{L-1})$ of these subsets.

## Remarks

- The source writes the widths as $d_i$ and the weight matrices as $W_i$; here they are $m_i$ and $W^{(i)}$.
- A vanishing column of $W^{(i+1)}$ means that the removed unit of layer $i$ contributes nothing to the next layer; together with the rows in the strict case this is the parameter-space realization of deleting hidden units from the network.
- The source calls these simply subnetworks; the page qualifies the term because [[shahverdi2026learning]] also defines a different notion for convolutional networks.
