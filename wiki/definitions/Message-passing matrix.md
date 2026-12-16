---
type: definition
kind: object
summary: "The matrix c_r I + c_a A that combines a node's own feature and its neighbors' aggregate in a message-passing network with residual and aggregation weights."
source: "[[digiovanni2023oversquashing]]"
locator: "Definition 3.1"
review: draft
---

For a graph shift operator $A$ and positive weights $c_{\mathrm{r}}, c_{\mathrm{a}}$ as in [[Message-passing network with residual and aggregation weights]], the **message-passing matrix** is

$$S_{\mathrm{r},\mathrm{a}} := c_{\mathrm{r}} I + c_{\mathrm{a}} A,$$

an $N \times N$ matrix that combines the node's own feature with the aggregate of its neighbors' features in one linear step of the network.

> [!notation]
> - $S_{\mathrm{r},\mathrm{a}}$ — the message-passing matrix; the source writes it `\boldsymbol{\mathsf{S}}_{\mathsf{r},\mathsf{a}}`.

```quote
For a graph shift operator $\boldsymbol{\mathsf{A}}$ and constants $c_{\mathsf{r}},c_{\mathsf{a}}>0$, we define $\boldsymbol{\mathsf{S}}_{\mathsf{r},\mathsf{a}}:=c_{\mathsf{r}}\mathbf{I}+c_{\mathsf{a}}\boldsymbol{\mathsf{A}}\in\mathbb{R}^{n\times n}$ to be the message-passing matrix adopted by the $\mathsf{MPNN}$.
```

## Remarks

The source writes the number of nodes as `n`; this note inherits $N$ from [[Message-passing network with residual and aggregation weights]].
