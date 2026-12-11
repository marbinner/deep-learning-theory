---
type: assumption
axis: data
summary: "The training data is a compendium of English text of several trillion tokens, made of documents from the internet and open-source text datasets."
source: "[[clark2022unified]]"
locator: "Section 2"
review: draft
---

The training corpus is a compendium of English language text of several trillion tokens, built from documents from the internet together with open-source text datasets — the corpus described by Rae et al. (2021). Its size and the absence of overfitting make it effectively infinite for the runs of the source, which treats the final evaluation value as the loss of a model trained to convergence.

```quote
We train on a multi-trillion-token compendium of English language text comprising documents from the internet alongside open-source text datasets, details of which are given in Rae et al. (2021). In this setting Kaplan et al. (2020) argue that the converged performance of a model trained on a dataset of infinite size is a power-law in the model’s parameter count $N$. Our dataset is not infinite, but its size – and the lack of any observed overfitting – make this a reasonable approximation.
```

## Remarks

- The condition fixes the input distribution and the vocabulary, both of which enter the prefactors of a scaling law and not its exponents.
- The source says that the dataset is not infinite and that treating it as such is an approximation; the sizes of its models and its token count are given in its Appendix A.
- The source tokenizes with SentencePiece, 32,000 tokens with a byte-level backoff; the vocabulary is part of the condition because the loss is a cross-entropy per token over that vocabulary.
