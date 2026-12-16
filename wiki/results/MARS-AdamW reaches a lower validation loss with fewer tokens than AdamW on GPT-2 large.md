---
type: result
summary: In the MARS experiments on GPT-2 large trained on OpenWebText, MARS-AdamW reaches a validation loss of 2.58 with 28 billion tokens where AdamW needs 50 billion, and achieves a best validation loss of 2.511 against 2.568 for AdamW.
rigor: empirical
provenance: published
source: "[[yuan2024mars]]"
locator: "Section 1 and Section 4.2, Figure 1"
assumes: ["[[OpenWebText]]", "[[Next-token prediction on text]]", "[[Cross-entropy of the next token]]", "[[MARS optimizer]]", "[[AdamW]]", "[[The MARS experiments use MARS-approx]]"]
unreported: [initialization, regime]
architectures: ["[[Transformers]]"]
about: ["[[Variance reduction in deep learning]]"]
review: draft
---

In the experiments of the source on GPT-2 large (770 million parameters) trained on [[OpenWebText]] with the [[Cross-entropy of the next token|next-token cross-entropy]] and [[Next-token prediction on text|next-token prediction]], with [[The MARS experiments use MARS-approx|MARS-approx]] as the default configuration of the [[MARS optimizer|MARS]] method, MARS-AdamW reaches a validation loss of 2.58 with 28 billion tokens while [[AdamW]] requires 50 billion tokens to reach that loss, and MARS-AdamW reaches a final validation loss of 2.51. Across the learning-rate settings explored, the best validation losses of MARS-AdamW and MARS-Lion are 2.511 and 2.534, against 2.568, 2.565 and 2.606 for AdamW, Lion and Muon. The source also reports that on the downstream task HellaSwag, MARS reaches 44.64% accuracy against 41.70% for AdamW after training on 50 billion tokens.

```quote
Empirically, we evaluated MARS on GPT-2 fine-tuning tasks using the OpenWebText dataset. It demonstrates superior performance on GPT-2 large: AdamW requires 50 billion tokens to reach a validation loss of 2.58, whereas MARS only requires 28 billion tokens, and it achieves a final validation loss of 2.51. Furthermore, on the downstream task Hellaswag, MARS improved accuracy to 44.64%, outperforming AdamW’s 41.70% after training on 50 billion tokens.

[...]

Notably, the best validation losses of MARS-AdamW and MARS-Lion achieved in our GPT-2 large experiments are 2.511 and 2.534. For comparison, the best validation losses are 2.568, 2.565 and 2.606 for AdamW, Lion and Muon.
```

## Method

The experiments use the nanoGPT implementation of the GPT-2 architecture on OpenWebText, whose training and validation sets contain approximately 9 billion and 4.4 million tokens, with three GPT-2 sizes of 125M, 355M and 770M parameters, biases disabled, GeLU activations and dropout rate zero (Section 4.1). The curves show training and validation losses against training tokens and wall-clock time, with training-loss curves smoothed by an exponential moving average (Figure 1 and Section 4.2).

## Remarks

- The source reports that MARS-AdamW and MARS-Lion have a slightly higher per-iteration cost than AdamW but consistently lower validation losses than AdamW, Muon and Lion within equivalent training durations (Section 4.2).
- The source's theoretical convergence result (Theorem B.6) is for the MARS-AdamW algorithm rather than the MARS-approx variant used in the experiments.
- The source does not report the initialization of the models.
