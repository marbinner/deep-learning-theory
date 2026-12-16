---
type: definition
kind: object
axis: algorithm
summary: "A hidden-state vector at the arrow token after demonstrations, extracted with a dummy query and patched into a forward pass on the query alone."
source: "[[hendel2023incontext]]"
locator: "Sections 2.2 and 3.1, Figure 2"
review: draft
---

A prompt for a task ends with a query $x$ followed by an arrow token. To compute the **in-context task vector** $\omega$ of the demonstrations, replace the query by a dummy query, run the model on the demonstrations followed by the dummy query and the arrow token, and take the hidden state of the arrow token at an intermediate layer $l$:

$$\omega = \text{hidden state of the arrow token at layer } l.$$

The vector does not depend on the query $x$, because $x$ is absent from this forward pass. To use it, run a forward pass on the query $x$ and the arrow token alone, with the arrow token's hidden state at layer $l$ replaced by $\omega$; the remaining layers then produce the prediction from $x$ and $\omega$ without access to the demonstrations.

```quote
Figure 2: Separating $\mathcal{A}$ and $f$. To
make $\boldsymbol{\theta}$ independent of the query $x$, we use a dummy query ($x^{\prime}=\mbox{Plum}$) and use the representation of $\rightarrow$ at the $L^{th}$ layer as $\boldsymbol{\theta}$. The vector $\boldsymbol{\theta}$ is then patched at the same layer during a forward pass of a transformer that only takes $x$ and $\rightarrow$ as input, to prevent the direct dependence of $f$ on $S$.
```

> [!notation]
> - $\omega$ — the in-context task vector: the hidden state of the arrow token at an intermediate layer after the demonstrations and a dummy query.

## Remarks

The source writes the task vector as `\boldsymbol{\theta}` and the intermediate layer as `L`; this note writes $\omega$ and $l$, because $\theta$ denotes all trainable parameters and $L$ the depth in this wiki's notation. Its "task vector" is an activation-space vector, whereas the wiki's [[Task vector]] is the difference of fine-tuned weights; the source notes the shared name and motivation in its footnote 2. The vector differs from a [[Function vector]] in construction: it is one token's hidden state at one layer rather than the sum of task-conditioned mean outputs of selected attention heads, and it is patched into a forward pass rather than added to a layer's output.
