---
type: result
summary: Replacing a layer's residual stream by a k-sparse autoencoder reconstruction changes the model's downstream loss only slightly, following a power law in the reconstruction error that breaks when the sparsity is modulated at test time.
rigor: empirical
provenance: published
source: "[[gao2024scaling]]"
locator: "Section 4.1"
assumes: ["[[Sparse autoencoder]]", "[[Tied initialization of a sparse autoencoder]]", "[[Residual stream activations of GPT-2 small and of the GPT-4 family]]", "[[Next-token prediction on text]]", "[[Causal language modeling on natural text]]"]
architectures: ["[[Transformers]]"]
unreported: [regime]
about: ["[[Causal cost of reconstruction error]]", "[[Evaluating sparse autoencoders]]"]
review: draft
---

For autoencoders trained on the residual stream activations of GPT-2 small at layer 8 and of the GPT-4 family models five sixths of the way in ([[Residual stream activations of GPT-2 small and of the GPT-4 family]]), substituting the residual stream at those layers by the reconstruction of a $k$-sparse autoencoder changes the model's downstream loss by an amount that follows a clean power law in the mean squared reconstruction error: at a fixed sparsity level $L_0$, as the number of latents grows, the mean squared error and both the Kullback-Leibler divergence and the delta cross-entropy fall together along a power law, and $k$-sparse autoencoders improve more on downstream loss than on mean squared error over prior methods. The relation is not a bound that holds everywhere: the paper reports that it breaks when the sparsity $k$ is modulated at test time, and that the zero-ablation baseline — the cross-entropy loss when the residual stream is set to zero — is so high that even a very poorly explaining reconstruction scores high on the fraction of loss recovered, reporting 98.2% for its 16 million latent autoencoder.

```quote
An autoencoder with non-zero reconstruction error may not succeed at modeling the features most relevant for behavior (Braun et al., 2024). [...] In both cases, we test an autoencoder by replacing the residual stream by the reconstructed value during the forward pass, and seeing how it affects downstream predictions. We find that $k$-sparse autoencoders improve more on downstream loss than on MSE over prior methods (Figure 5a). We also find that MSE has a clean power law relationship with both KL divergence, and difference of cross entropy loss (Figure 5b), when keeping sparsity L0 fixed and only varying autoencoder size. Note that while this trend is clean for our trained autoencoders, we can observe instances where it breaks such as when modulating $k$ at test time (see Section 5.3).
```

## Method

The substitution is measured by replacing the residual stream at the layer the autoencoder reads by the autoencoder's reconstruction of that activation during the forward pass and measuring the change in the model's next-token predictions: the Kullback-Leibler divergence from the original output distribution and the cross-entropy loss, the latter as the difference to the cross-entropy of a perfect autoencoder (delta cross-entropy), since a perfect reconstruction would still leave a non-zero cross-entropy. The autoencoders are $k$-sparse (TopK) autoencoders trained on the residual stream activations of GPT-2 small at layer 8 and of the GPT-4 family models five sixths of the way in ([[Residual stream activations of GPT-2 small and of the GPT-4 family]]), at a context length of 64 tokens. The power-law relation between mean squared error and the two downstream losses is measured at a fixed sparsity level $L_0$ while the number of latents varies, and the break is reported when $k$ is changed at test time rather than kept at its training value (Section 5.3). The zero-ablation baseline comparison is the paper's critique of the fraction-of-loss-recovered metric, with the zero-ablation loss of the original model as denominator.

## Remarks

The result is about the average downstream loss over the evaluated tokens, not about any individual behavior or token: the paper does not report how the downstream change is distributed over the inputs, and it says that raw loss numbers are difficult to interpret in absolute terms. The 98.2% figure is for the 16 million latent autoencoder on GPT-4 activations. The evidence is for GPT-2 small and the GPT-4 family at the sizes and sparsity levels of the paper, not for language models generally.