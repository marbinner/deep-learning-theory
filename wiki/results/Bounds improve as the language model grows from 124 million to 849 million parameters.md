---
type: result
summary: Among GPT-2 variants of 124 to 849 million parameters pretrained with SubLoRA on the same OpenWebText corpus, the bits-per-dimension generalization bound improves as the model grows, and the smallest model achieves the worst bound.
rigor: empirical
provenance: published
source: "[[lotfi2024languagemodels]]"
locator: "Section 7.1, Table 3 and the caption of Figure 3"
assumes: ["[[Training set drawn independently from the data distribution]]", "[[Bounded loss on one example]]", "[[Compressed model whose bound beats random guess]]"]
architectures: ["[[Transformers]]"]
unreported: [target, initialization]
review: draft
---

At a fixed training set, the generalization bounds of [[Non-vacuous finite-hypothesis bounds hold for models with nearly a billion parameters trained on the OpenWebText corpus]] improve as the model grows: among GPT-2 variants of 124 million to 849 million parameters pretrained from scratch on OpenWebText in the [[SubLoRA]] parameterization, the smallest model achieves the worst bits-per-dimension bound, $12.12$, and the larger models achieve bounds between $11.95$ and $12.10$ (Table 3); the top-1 error bounds are between $95.99\%$ and $96.69\%$ across the five sizes; the paper reports the improvement with model size for the bits-per-dimension bounds and says classification error bounds consistently favor smaller models (Figure 3). The paper says it is not aware of any convincing demonstration that generalization bounds improve with more parameters on models of practical sizes, and that the mechanism by which larger models become more compressible is not clear.

```quote
Surprisingly, we find that our generalization bounds in fact improve with model size, even as the training dataset is held fixed. With our SubLoRA compression, larger models find even simpler representations of the data given a fixed training set. [...] the mechanism by which larger models become more compressible is not clear, and we believe this result is noteworthy and requires further investigation.
```

## Method

The paper trains each model size with its own hyperparameter grid search (a thorough sweep for the 124M model, a limited set for the larger ones, which the paper lists as a limitation), compresses each with SubLoRA, quantization and arithmetic coding, and evaluates the bound on a subsample of $10{,}000$ documents (Table 3, Figure 3). The bits needed to encode the model and the bits the model needs to encode the data are counted separately (Figure 3), and the source says that adding the two gives a compression of the training dataset, closely related to its generalization bounds.

## Remarks

- The finding is about the bounds that this compression procedure computes, not about the test error of the models: the paper does not report the test error of the larger models, and the generated text of a SubLoRA-pretrained model is often ungrammatical (Appendix F).
- The larger models were pretrained with fewer hyperparameter settings than the smallest one, so the tightest bounds achievable for them are probably stronger than reported (Note 0, Limitations); the trend could be stronger or weaker than measured.
- The paper attributes the improvement to larger models finding simpler representations of the data given a fixed training set, and says the mechanism requires further investigation; no explanation is proved.