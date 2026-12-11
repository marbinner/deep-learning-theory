---
type: result
summary: On GPT-2 small, Pythia-410M and Pythia-1.4B, transcoders are equal to or better than sparse autoencoders on the trade-off of sparsity against cross-entropy, and about as interpretable in a blind comparison.
rigor: empirical
provenance: published
source: "[[dunefsky2024transcoders]]"
locator: "Abstract; Section 4, Table 1 and Figure 3"
assumes: ["[[Transcoder]]", "[[Causal language modeling on natural text]]", "[[Next-token prediction on text]]", "[[Adam]]", "[[Sparse autoencoders and transcoders are trained and evaluated on OpenWebText]]"]
architectures: ["[[Transformers]]"]
unreported: [initialization]
about: ["[[Transcoders and crosscoders]]"]
review: draft
---

On GPT-2 small, Pythia-410M and Pythia-1.4B, a [[Transcoder]] trained on an MLP sublayer is on or above the Pareto frontier of a sparse autoencoder trained on the same activations, where the frontier trades the mean number of active features against the cross-entropy of the model with the sublayer replaced by the dictionary's reconstruction. In a blind comparison on Pythia-410M layer 15, a human rater judged 41 of 50 transcoder features interpretable and 1 uninterpretable, against 38 and 4 for the sparse autoencoder.

```quote
We then successfully train transcoders on language models with 120M, 410M, and 1.4B parameters, and find them to perform at least on par with SAEs in terms of sparsity, faithfulness, and human-interpretability.
```

## Method

The dictionaries are trained on 60 million tokens of OpenWebText in batches of 4096 sequences of 128 tokens, with [[Adam]] at a learning rate of $2 \times 10^{-5}$ and the sparsity coefficient swept separately for the autoencoders and the transcoders (Appendix E). The comparison is made on 3.2 million tokens of the same corpus. Sparsity is the mean number of active features per token, the $L_0$ norm of the activations; faithfulness is the rise in cross-entropy when the MLP sublayer of the model is replaced by the dictionary's reconstruction of its output. For interpretability, 50 random features of a Pythia-410M layer-15 transcoder and 50 of a sparse autoencoder on the MLP input of the same layer were shown with their maximally activating examples, shuffled, and the rater recorded whether each had an interpretable pattern before learning which dictionary it came from (Section 4.1). The paper reports that the autoencoders might have done better under a hyperparameter sweep of their own, since both were trained with the learning rate chosen for the transcoders (Section 4.2.2).

## Remarks

- The three models are the ones the paper trains on: GPT-2 small, Pythia-410M and Pythia-1.4B. The interpretability comparison is one layer of one of them.
- The paper also reports that the gap between the two methods seems to widen on the larger models, and that a blind case study of nine features of a GPT-2 small layer-8 transcoder recovered interpretable circuits (Section 5.1).
- The result is a comparison of two methods on one corpus and three models; it does not say that transcoders are more interpretable in general, and the authors call the interpretability measure a proxy.
