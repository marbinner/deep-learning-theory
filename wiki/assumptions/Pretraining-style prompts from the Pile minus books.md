---
type: assumption
summary: The prompts are short sequences from the Pile minus books, cut at a target token that the model predicts correctly and that is not trivial, and the replacement model is evaluated on predictions made with a confidence below 80 per cent.
axis: data
source: "[[Ameisen et al. 2025]]"
locator: "Additional Evaluation Details"
review: draft
---

The prompts on which the replacement model and the attribution graphs are evaluated are short sequences from the Pile with the books removed, cut at a target token that the model predicts correctly, whose dataset density is below $10^{-4}$, which does not appear elsewhere in the context, and whose loss is above 0.2. The density and the loss filter out stop tokens and common tokens such as articles and punctuation, and predictions that come from completing a multi-token word, from fuzzy induction or from memorized text; the exclusion of tokens that appear earlier in the context removes the graphs whose score is produced mostly by attention. The replacement-model evaluation keeps only predictions made with a confidence below 80 per cent.

```quote
To evaluate our replacement model and attribution graphs, we curated a dataset of random but nontrivial pretraining tokens. Specifically, we considered short sequences from the Pile (minus books) dataset and target tokens where
```

## Remarks

- The source reports the size of the evaluation set, 260 prompts, for the graph evaluation only: it says that this number was chosen because generating graphs is expensive. It does not report the number of prompts behind the replacement model's 50 per cent.
- The same section gives the prompt and graph lists for a sample of this set, which is the evaluation set of the source's 18-layer model.
