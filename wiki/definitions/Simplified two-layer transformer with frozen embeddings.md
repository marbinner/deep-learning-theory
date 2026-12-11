---
type: definition
kind: object
summary: The two-layer transformer of the birth-of-a-transformer analysis, with random embeddings and most of the value and output matrices frozen, and only the second output matrix, the key-query matrices and a linear feed-forward layer trained.
axis: [architecture, initialization]
source: "[[bietti2023birth]]"
locator: "Section 4.2"
review: draft
---

The **simplified two-layer transformer with frozen embeddings** is the model of [[bietti2023birth]]. It has two attention layers with one head each, and its token embeddings, output embeddings and positional embeddings are drawn at random and frozen throughout training. The query matrices of both layers are fixed to the identity, so that each key matrix plays the role of both key and query, and the value and output matrices of the first layer and the value matrix of the second are frozen at random initialization. Only the output matrix of the second layer, the two key-query matrices and a single linear feed-forward layer after the second attention block are trained.

```quote
We consider a simpler two-layer transformer which is more interpretable with the memory viewpoint, and will help us analyze learning dynamics both empirically and theoretically. [...] We freeze input, output and positional embeddings ($W_{E}(k),W_{U}(k),p_{t}$) to their random initialization throughout training. [...] We fix $W_{Q}^{1}=W_{Q}^{2}=I_{d}$, so that $W_{K}^{1}$ and $W_{K}^{2}$ play the role of both key and query matrices. [...] We freeze $W_{V}^{1}$, $W_{O}^{1}$, and $W_{V}^{2}$ to random initialization. [...] We use a single linear feedforward layer after the second attention block, with weight matrix $W_{F}$.
```

## Remarks

- The frozen matrices are not trained, so the model is not a lazy or neural-tangent-kernel approximation: the trained key-query matrices enter the loss nonlinearly.
- The model keeps the residual connections of the transformer and adds the feed-forward output to the residual stream; the source drops the normalisation layers to simplify the analysis.
- The source argues that the simplifications keep the mechanism it studies: the same synthetic task produces an induction head in a standard two-layer transformer, which its Section 5 and Appendix E compare with the simplified model.