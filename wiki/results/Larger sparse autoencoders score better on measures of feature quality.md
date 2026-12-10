---
type: result
summary: Downstream loss, probe loss, explanation scores and ablation sparsity all generally improve as the number of latents of a sparse autoencoder grows.
rigor: empirical
provenance: published
source: "[[gao2024scaling]]"
locator: "Section 4"
assumes: ["[[Sparse autoencoder]]", "[[Tied initialization of a sparse autoencoder]]", "[[Next-token prediction on text]]", "[[Causal language modeling on natural text]]"]
architectures: ["[[Transformers]]"]
unreported: [data]
about: ["[[Sparse autoencoders]]", "[[Evaluating sparse autoencoders]]"]
review: draft
---

On the residual streams of GPT-2 small and GPT-4, four measures of the quality of a sparse autoencoder's features generally improve as the number of latents grows: the downstream language-modeling loss when the residual stream is replaced by the reconstruction, the cross-entropy of the best linear probe for each of 61 hypothesized features, the precision and recall of an n-gram explanation of a latent's activations, and the sparsity of the effect of ablating a latent on the logits. The number of active latents acts differently on the measures: more active latents make explanations by token patterns worse, but make probe loss and ablation sparsity better.

```quote
We also introduce several new metrics for evaluating feature quality based on the recovery of hypothesized features, the explainability of activation patterns, and the sparsity of downstream effects. These metrics all generally improve with autoencoder size.
```

## Method

The autoencoders are TopK sparse autoencoders trained on the residual stream of GPT-2 small at layer 8 and of the GPT-4 family models at five sixths of the depth, with a context length of 64 tokens. Downstream loss is the difference of the model's cross-entropy from that of a perfect autoencoder when the residual stream is replaced by the reconstruction. Probe loss is the best cross-entropy over latents of a one-dimensional logistic probe for each of 61 binary tasks. Explainability is measured with Neuron to Graph, which fits a set of n-gram patterns with wildcards to the top activations of a latent and scores precision and recall on held-out activations. Ablation sparsity is the square of the ratio of the sum of the absolute values of the vector of logit changes to its Euclidean norm, divided by the number of affected logits and future tokens; the paper writes it as `(L_1/L_2)^2`.

## Remarks

The paper reports that the probe metric leans on strong assumptions about which features are natural, that the n-gram method captures only simple patterns, and that all the trends break as $k$ approaches the dimension of the residual stream, where the latents become dense. It reports that a large fraction of the random activations of features it finds in GPT-4 are not adequately monosemantic, and calls this a limitation rather than a result about the features. The measures are its own proposals; the result is that they improve with size, not that they measure interpretability exactly.