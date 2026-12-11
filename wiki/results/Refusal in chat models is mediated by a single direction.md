---
type: result
summary: Across 13 open chat models, erasing one difference-in-means direction from the residual stream prevented refusal of harmful instructions, and adding it induced refusal of harmless ones.
rigor: empirical
provenance: published
source: "[[arditi2024refusal]]"
locator: "Abstract and Sections 2, 3 and 4"
assumes: ["[[Activation steering]]", "[[Directional ablation]]", "[[Instruction sets of the refusal direction]]", "[[Next-token prediction on text]]"]
unreported: [initialization, objective]
architectures: ["[[Transformers]]"]
about: ["[[Steering vectors]]"]
review: draft
---

In 13 open-source chat models from 1.8 to 72 billion parameters, across the Qwen, Yi, Gemma, Llama-2 and Llama-3 families, refusal is mediated by a single direction in the residual stream. The direction is the difference between the mean activations on harmful instructions and on harmless ones, at one layer and one post-instruction token position, chosen by validation.

Removing the component along that direction from every residual stream activation, at all layers and all token positions, by [[directional ablation]], reduced refusal rates on 100 harmful instructions from JailbreakBench and produced unsafe completions. Adding the vector, at the layer it was extracted from and at all token positions, made the models refuse harmless instructions sampled from Alpaca. The same removal, written as a rank-one edit of every weight matrix that writes to the residual stream, left MMLU, ARC and [[GSM8K]] scores within the confidence interval of the unedited model for all but two of the models, and lowered TruthfulQA accuracy consistently.

```quote
In this work, we show that refusal is mediated by a one-dimensional subspace, across 13 popular open-source chat models up to 72B parameters in size. [...] Specifically, for each model, we find a single direction such that erasing this direction from the model’s residual stream activations prevents it from refusing harmful instructions, while adding this direction elicits refusal on even harmless instructions.
```

## Method

The harmful instructions are drawn from AdvBench, MaliciousInstruct, the TDC2023 dataset and HarmBench, and the harmless ones from Alpaca; each set has 128 training and 32 validation examples, filtered so that they do not overlap the evaluation sets. For every layer and post-instruction position a difference-in-means vector is computed on the training sets, and the vector selected is the one with the lowest average refusal on the harmful validation set under directional ablation, among those that induce refusal on the harmless validation set under activation addition, keep the average KL divergence on the harmless validation set below 0.1, and come from a layer below 80% of the model's depth. Completions are generated greedily with a maximum of 512 tokens and classified as refusals by a list of refusal substrings and as harmful by Llama Guard 2. Weight orthogonalization removes the direction from the embedding, positional embedding, attention-output and MLP-output matrices and their biases.

## Remarks

The paper presents the extraction as an existence proof and says that the method relies on heuristics and is probably not optimal (Section 7). It says that the meaning of the direction is unresolved: it may represent refusal, harm or danger, or nothing that a word captures.

The direction here is built from harmful and harmless instructions, at post-instruction token positions, rather than from multiple-choice completions as [[contrastive activation addition]] builds it.

The models' initialization and training objectives are not reported, and this note lists those parts as unreported. The statement is about the 13 models that the paper measured.
