---
type: assumption
axis: initialization
summary: "The parameters of the model are drawn at random and the model is measured before any training."
source: "[[liang2022mind]]"
locator: "Section 1, Figure 1(c), and Section 2.3"
review: draft
---

The weights of the model are drawn at random and the model has not been trained: its embeddings are those of a randomly initialized network. Different draws of the initialization give different random encoders.

```quote
Interestingly, this phenomenon still holds even when we embed using multi-modal models with random weights (Figure 1 (c)). [...] In Figure 2 (c), we randomly initialized a model 25 times, and plotted its extracted embeddings on the same real data (i.e., MSCOCO Caption) via UMAP visualization (41).
```

## Remarks

- The source does not name the distribution of the random weights for these experiments; it says only that the models have random weights and that each random initialization forms a distinct cone (Section 2.3).
- The assumption describes the untrained encoder; it is not a claim about the initialization of a network during training.
