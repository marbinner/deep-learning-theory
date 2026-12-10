---
type: result
rigor: empirical
provenance: published
source: "[[hu2021lora]]"
locator: "Section 7.2, Table 6"
summary: On GPT-3 175B, adapting both the query and value projections with a rank-one update reaches validation accuracy close to that of higher ranks on WikiSQL and MultiNLI, while adapting the query projection alone needs a larger rank.
assumes: ["[[Low-rank adaptation (definition)]]", "[[The second adapter factor is zero at initialization]]", "[[WikiSQL]]", "[[MultiNLI]]"]
unreported: [objective]
models: []
architectures: ["[[Transformers]]"]
about: ["[[Low-rank adaptation]]"]
review: draft
---

Fine-tune GPT-3 175B with [[Low-rank adaptation (definition)|low-rank adaptation]] of rank $r$ on the query and value projection matrices of all 96 layers, on [[WikiSQL]] and [[MultiNLI]], and evaluate validation accuracy. With both projections adapted, rank one reaches $73.4$ on WikiSQL and $91.3$ on MultiNLI, against $73.8$ and $91.6$ at rank eight and $73.5$ and $91.4$ at rank sixty-four. With only the query projection adapted, rank one reaches $68.8$ on WikiSQL and $90.7$ on MultiNLI, and the paper reports that this needs a larger rank: the accuracy rises to $70.5$ at rank four and $70.4$ at rank eight on WikiSQL. The paper concludes that a rank as small as one suffices when both projections are adapted.

```quote
To our surprise, a rank as small as one suffices for adapting both $W_{q}$ and $W_{v}$ on these datasets while training $W_{q}$ alone needs a larger $r$.
```


## Method

The paper fine-tunes GPT-3 175B with low-rank adaptation on WikiSQL and MultiNLI, adapting the query and value projections of all 96 layers, or the query projection alone, and reports validation accuracy for ranks one, two, four, eight and sixty-four (Section 7.2, Table 6). The standard deviations across random seeds are reported as $\pm 0.5\%$ for WikiSQL and $\pm 0.1\%$ for MultiNLI. The paper's GPT-3 experiments use AdamW for 2 epochs with batch size 128 and weight decay $0.1$, a linear learning-rate schedule after 250,000 warmup tokens, and a learning rate tuned for each dataset and method (Appendix D.4, Table 12).

## Remarks

- The finding is about these two datasets and this model, not about every task: the paper says it does not expect a small rank to work for every task or dataset, and gives adapting to a different language as a case where a larger rank could be needed.
- The table reports one number per cell, averaged over random seeds; the standard deviations are those the paper reports for the dataset.
- The paper also reports the overlap of the subspaces learned at rank eight and rank sixty-four, and reads it as evidence that the update has a small intrinsic rank; that analysis is not part of this statement.
