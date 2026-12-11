---
type: assumption
summary: The text on which a lens is fitted and evaluated is natural text held out from the fitting of the lens, from the model's pretraining validation split where it is public and from the Pile or OPT validation sets where it is not.
axis: data
source: "[[belrose2023tuned]]"
locator: "Section 3, Implementation details"
review: draft
---

The text on which a lens is fitted and on which it is evaluated is natural text held out from the fitting of the lens: sequences drawn from the validation split of the corpus that the model was pretrained on where that split is public, and, where it is not, from the Pile validation set for GPT-2 and BLOOM and from the OPT validation set for OPT. The lens is fitted on one slice of that text and evaluated on a separate slice, documents are concatenated and split into chunks of uniform length, and the model is frozen throughout.

```quote
Documents are concatenated and split into uniform chunks of length 2048. We evaluate all models on a random sample of 16.4M tokens from their respective pretraining validation sets.
```

## Remarks

- The condition says that the text is natural text held out from the fitting of the lens, and not that it is held out from the pretraining of the model: the source does not say that the Pile validation set it uses for GPT-2 and BLOOM is held out from their pretraining.
- The source reports the size of the evaluation sample, 16.4 million tokens, and the chunk length, 2048 tokens, which are the numbers of its experiments rather than part of the condition.
