---
type: assumption
summary: The embeddings of the examples are the outputs of one deep network, the same network applied to every example.
axis: architecture
source: "[[balestriero2022]]"
locator: "Section 2"
review: draft
---

The representation is given by a deep network: there is a network $f_\theta$ with parameters $\theta$, applied to every example, whose outputs are the rows of the matrix

$$Z = \bigl[f_\theta(x_1), \dots, f_\theta(x_n)\bigr]^\top \in \mathbb{R}^{n \times m} .$$

The network is not specified: it may be any deep network, and a statement that holds under this condition names the deep network as its architecture and no particular family. The width of the representation it produces is not fixed by this condition, and it bounds the rank that the optimum of the Barlow Twins loss can have, together with the input dimension and the rank of the relation matrix.

```quote
Lastly, we will also denote by ${\bm{Z}}\in\mathbb{R}^{N\times K}$ the matrix of feature maps or embeddings obtained from a model $f_{\theta}$ —commonly a Deep Network— such as ${\bm{Z}}\triangleq[f_{\theta}({\bm{x}}_{1}),\dots,f_{\theta}({\bm{x}}_{N})]^{T}$
```

> [!notation]
> - $Z$ — the matrix of embeddings of the dataset, in $\mathbb{R}^{n \times m}$: row $i$ is the embedding of example $i$.

## Remarks

- The source writes the matrix as `{\bm{Z}}`, the dimension as `K`, the number of examples as `N` and the network as `f_{\theta}`; this wiki writes $Z$, $m$, $n$ and $f_\theta$, whose symbols are those of the wiki.
- The condition fixes that one network produces all the embeddings; it does not fix the architecture, and a statement that holds under it inherits the deep network as its architecture without naming a particular family.
