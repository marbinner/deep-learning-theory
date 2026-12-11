---
type: result
summary: At a fixed number of active latents, a k-sparse autoencoder reconstructs activations better than an L1-penalized one, and the gap grows with the dictionary size.
rigor: empirical
provenance: published
source: "[[gao2024scaling]]"
locator: "Section 2.3"
assumes: ["[[Sparse autoencoder]]", "[[Tied initialization of a sparse autoencoder]]", "[[Next-token prediction on text]]", "[[Causal language modeling on natural text]]"]
quantity: ["[[Normalized reconstruction error]]"]
architectures: ["[[Transformers]]"]
unreported: [data]
about: ["[[Sparse autoencoders]]", "[[Evaluating sparse autoencoders]]"]
review: draft
---

At a fixed number of active latents, a k-sparse autoencoder, which keeps the $k$ largest latents, has a better reconstruction-sparsity trade-off than a ReLU autoencoder with an L1 penalty: at 32,768 latents its normalized reconstruction error is lower at the same sparsity, and the gap grows with the dictionary size, so that the scaling law of the error against size is steeper for the k-sparse rule.

```quote
It empirically outperforms baseline ReLU autoencoders on the sparsity-reconstruction frontier (Figure 2a), and this gap increases with scale (Figure 2b).
```

## Method

The comparison is on autoencoders trained on the residual stream of GPT-2 small, at 32,768 latents for the frontier in Figure 2a and at a sparsity of 128 active latents for the scaling laws in Figure 2b. The frontier plots the normalized reconstruction error against the number of active latents; the second comparison plots the error against the dictionary size at a fixed sparsity. Non-TopK autoencoders cannot set an exact number of active latents, so their curves are interpolated in log-log space. The paper also compares a gated autoencoder and a ProLU activation, and reports that the k-sparse rule has the best performance overall.

## Remarks

The paper attributes the improvement to the way the L1 penalty shrinks all positive activations towards zero, which the TopK rule avoids, and reports that refining the activations of a trained autoencoder with a fixed decoder improves the reconstruction of L1 models more than that of k-sparse ones. The comparison is at the dictionary sizes and sparsity levels the paper trains, and the paper says that reconstruction becomes trivial as the number of active latents approaches the activation dimension, where the frontier ends.