---
type: result
summary: A one-million-feature crosscoder trained on the middle layer of Claude 3 Sonnet and its base model separates their features into shared, base-specific and finetune-specific groups, with four to five thousand specific to each model.
rigor: empirical
provenance: published
source: "[[Lindsey et al. 2024]]"
locator: "Section 4.3"
assumes: ["[[Crosscoder]]", "[[A crosscoder reconstructs the residual stream at each layer it reads]]", "[[A crosscoder is trained with an L1 penalty on its per-layer decoder norms]]"]
architectures: ["[[Transformers]]"]
unreported: [data, initialization, algorithm]
about: ["[[Transcoders and crosscoders]]"]
review: draft
---

A [[Crosscoder]] with one million features trained on the residual stream of the middle layer of Claude 3 Sonnet and of the base model from which it was finetuned separates the features into three groups: features whose decoder norm is large in both models, features whose norm is large only in the base model, and features whose norm is large only in the finetuned model. The last two groups have between four and five thousand features each.

```quote
To test this, we looked at the relative norms of feature decoder weights in the two models. Remarkably, we found that features cluster into three obvious groups – base model-specific features, finetuned model-specific features, and shared features. In this example, there are between four and five thousand model-specific features for each model, out of a total 1 million features.
```

## Method

The crosscoder reads and writes to the residual stream of the middle layer of both models, one layer in each, so that a feature's two decoder norms say how much it contributes in each. The source reads the groups off the relative norms of the decoder weights, and does not report a threshold beyond the clustering being visible in the plot. It gives examples of finetune-specific features, a refusal feature, a code-review feature and a feature for personal questions to the assistant, and of base-specific features, one for a model roleplaying a character and one for dialogues with a smartphone assistant, and says that the examples are cherry-picked and that most model-exclusive features are not immediately interpretable. For the shared features it reports that the decoder vectors are highly aligned in the two models in almost all cases, with a few thousand whose correlation is very low or negative, which it does not investigate. The source does not report the text, the training of either model, the optimizer or the initialization of the crosscoder.

## Remarks

- The source calls this experiment preliminary. It does not report how the middle layer was chosen, and the two models are Claude 3 Sonnet and the base model it was finetuned from, so the comparison is between two versions of one model and not between two architectures.
- The two models are versions of Claude 3 Sonnet, a transformer language model whose layer count and width the source does not report. It compares the approach with applying a sparse autoencoder trained on the base model to the finetuned one, which describes the difference in terms of the abstractions of the base model rather than in terms of model-specific features.
- The source trains another acausal crosscoder, on ten evenly spaced layers of three models of increasing size, and a nonnegative matrix factorization of the per-layer decoder norms is reported to separate the early layers of all the models, the late layers of all of them, and the middle layers of the smaller model from those of the larger two (Section 4.4).
