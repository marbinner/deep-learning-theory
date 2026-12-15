---
type: assumption
summary: After each attention sublayer, a ReLU MLP acts on each token separately and can compute any function of that token and its position index.
axis: architecture
source: "[[yehudai2025depth]]"
locator: "Section 3.1"
architectures: ["[[Transformers]]"]
review: draft
---

In each transformer layer, after self-attention and the residual addition, a ReLU MLP is applied to each token separately, with the same function across tokens but with the token's position index available as an extra input. The MLP is unrestricted in the sense that it can compute an arbitrary function of one token's embedding and index; in the source's constructions its size is at most polynomial in the number of nodes of the graph. Layer normalization can be folded into this unrestricted MLP without changing the results.

```quote
Finally, we apply an MLP $\mathcal{N}^{(\ell)}:\mathbb{R}^{m}\rightarrow\mathbb{R}^{m}$ with ReLU activations on each token separately (i.e. each column of $\tilde{X}^{(\ell)}$). The output of the MLP is $X^{(\ell)}$, and is the input to the next layer. We let $\sigma:\mathbb{R}\rightarrow\mathbb{R}$ denote the ReLU activation.
Critically, we assume that the MLP layer can compute arbitrary functions of each individual token embedding $X^{(\ell)}_{i}$.
While involved, this assumption is common in the theoretical literature (Sanford et al., 2024b, see e.g.) and enables a theoretical understanding of the modeling limitations imposed by the attention layer. However, we note that in all our constructions, the size of the MLP is at most polynomial in the number of nodes in the input graph.
Our MLP layers further incorporate arbitrary positional encodings of the index $i$ of each token embedding $\tilde{X}_{i}^{(\ell)}$, i.e.
$\mathcal{N}^{\ell}(\tilde{X}^{(\ell)})=(g(\tilde{X}_{1}^{(\ell)},1),\dots,g(\tilde{X}_{N}^{(\ell)},N)),$ for some $g$.
```

## Remarks

- The condition is an idealization: it removes any limitation from the MLP width and places the representational bottleneck in the attention layers, whose key, query and value matrices are $m \times m$ (Section 3.1).
- The source says that in all its constructions, the MLP size is at most polynomial in the number of nodes in the graph (Section 3.1).
- The source notes that standard positional encodings and normalization layers can be absorbed into this unrestricted per-token map (Section 3.1).
