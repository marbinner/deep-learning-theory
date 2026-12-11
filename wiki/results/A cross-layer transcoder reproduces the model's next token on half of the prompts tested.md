---
type: result
summary: A replacement model whose MLPs are a ten-million-feature cross-layer transcoder of an 18-layer transformer outputs the same most likely next token as the model on 50 per cent of the prompts tested.
rigor: empirical
provenance: published
source: "[[Ameisen et al. 2025]]"
locator: "From Cross-Layer Transcoder to Replacement Model"
assumes: ["[[Cross-layer transcoder]]", "[[Cross-layer transcoders are trained with a tanh sparsity penalty]]", "[[Cross-layer transcoder parameters are initialized uniformly]]", "[[Next-token prediction on text]]", "[[Pretraining-style prompts from the Pile minus books]]"]
architectures: ["[[Transformers]]"]
unreported: [algorithm]
about: ["[[Transcoders and crosscoders]]"]
review: draft
---

A replacement model in which a [[Cross-layer transcoder]] with 10 million features stands in for the MLPs of an 18-layer transformer outputs the same most likely next token as the original model on 50 per cent of a set of pretraining-style prompts. The prompts are a random sample restricted to the tokens that the model predicts correctly with a confidence below 80 per cent. The fraction rises with the size of the cross-layer transcoder and is higher than for a replacement model built from per-layer transcoders.

```quote
As a simple evaluation, we measure the fraction of completions for which the most likely token output of the replacement model matches that of the underlying model. The fraction improves with scale, and is better for CLTs compared to a per-layer transcoder baseline [...] Our largest 18L CLT matches the underlying model’s next-token completion on 50% of a diverse set of pretraining-style prompts from an open source dataset
```

## Method

The replacement model runs the original model's attention layers unchanged, and at each layer overwrites the MLP output with the sum of the cross-layer transcoder's decoders that write to that layer from the features of that layer and all earlier ones (Section "From Cross-Layer Transcoder to Replacement Model"). The 18-layer model has no MLP in layer 0, so its cross-layer transcoder has 17 layers; the 10 million features are the total across them. The comparison is with per-layer transcoders, one trained on each layer, and with the model's neurons thresholded at a range of values. The prompts are short sequences from the Pile, with the books removed, cut at a target token that the model predicts correctly with a confidence below 80 per cent and that is not trivial by the source's filters (Additional Evaluation Details); the source does not report how many prompts this evaluation used, only the 260 it used for the graph evaluation. It does not report the optimizer used to train the transcoder, and does not report how the 18-layer model was trained beyond that it is a pretraining-only model.

## Remarks

- The source reports that the replacement model's agreement improves with the number of features, and that at its largest size it is 50 per cent; it does not report a case in which the replacement model agrees with the original on every prompt.
- The evaluation is hard in the source's sense: one error anywhere in the computation changes the predicted token. The source therefore also uses a local replacement model, with the attention patterns and normalization denominators of one prompt fixed and the reconstruction error added back, to study that prompt.
- The same paper reports a normalized mean reconstruction error of about 11.5 per cent and a mean of 88 active features per token for the largest 18-layer run.
