---
type: result
summary: A one-layer and a three-layer transformer trained on WikiText with stochastic gradient descent grow sparse attention in the lowest layer and then freeze it, although the learning rate does not change.
rigor: empirical
provenance: published
source: "[[tian2023scan]]"
locator: "Section 8 and Figure 7"
assumes: ["[[WikiText corpus]]", "[[Next-token prediction on a text corpus]]", "[[Cross-entropy of the next token]]", "[[Stochastic gradient descent (definition)]]"]
shows: ["[[Attention concentration]]"]
about: ["[[Training dynamics of attention]]"]
architectures: ["[[Transformers]]"]
unreported: [initialization]
review: draft
---

The source trains a one-layer and a three-layer transformer on the [[WikiText corpus]] by [[stochastic gradient descent (definition)|stochastic gradient descent]], with a unified learning rate of 5 that does not change during training. In both models, the attention of the lowest self-attention layer becomes sparse during training and then freezes at some point: the attention map concentrates on fewer positions and stops changing.

```quote
Real-world Dataset. We also test our finding on WikiText [25] using both 1-layer and multi-layer Transformers with regular parameterization that computes $Y$ and $Z$ with embedding $U$. In both cases, attentions of the first layer freeze (and become sparse) at some point (Fig. ), even if the learning rate remains the same throughout training. More results are in Appendix .
```

## Method

Empirical. The source trains transformers with the standard parameterization, in which the token embeddings and the key, query and value matrices are trained rather than the reparameterized logits of its analysis, on WikiText. Its Figure 7 shows the attention maps of the lowest self-attention layer of a one-layer and of a three-layer transformer trained on WikiText-2 with SGD at learning rate 5, at several points of training; its Appendix G trains both WikiText-2 and WikiText-103 with a one-layer transformer and measures the average attention entropy on the validation set. The finding reported here is the sparse and then frozen first-layer attention; the paper also reports that the average entropy falls further as the learning rate grows (its Figure in Appendix G).

## Remarks

- This is an observation on two small models and one corpus, not a theorem; the theorem of the same paper is for a long synthetic sequence with no positional encoding.
- The statement says that attention becomes sparse and freezes; it does not say that the frozen positions are the informative ones. The paper's Figure 7 shows the attention maps, and the selection of positions is the subject of its Theorem 2, not of this observation.
- The source does not report the initialization for these runs in the passage of the figure.