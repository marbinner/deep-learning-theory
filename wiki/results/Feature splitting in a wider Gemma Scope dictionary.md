---
type: result
summary: In a 16k-latent Gemma Scope dictionary of layer 0, two latents track the first letter L, one for the lowercase letter and one for the uppercase, which the paper reports as feature splitting.
rigor: empirical
provenance: published
source: "[[chanin2024absorption]]"
locator: "Section 5.3, Feature splitting"
shows: ["[[Feature splitting]]"]
assumes: ["[[Sparse autoencoder (definition)]]", "[[The sparse autoencoder reconstructs its input activation]]", "[[Gemma-2-2B residual stream (definition)]]"]
unreported: [algorithm, initialization]
architectures: ["[[Transformers]]"]
review: draft
---

In the Gemma Scope dictionary of width 16k at layer 0 of Gemma-2-2B, with an average of 105 active latents, two encoder latents align with a linear probe for the first letter L: latent 7112 fires on tokens that start with lowercase "l", and latent 7657 fires on tokens that start with uppercase "L". The paper reports this as an instance of feature splitting, in which a feature that a narrower dictionary tracks with a single latent is tracked by two or more more specific latents of a wider one.

The paper also measures splitting with $k$-sparse probes: if the F1 score of a probe on the $k$ latents of a feature rises by more than a threshold when a further latent is added, the paper counts the added latent as a split of the feature, and it reports the mean number of splits per letter for all 16k and 65k dictionaries.

```quote
During our experiments, we found strong evidence of feature-splitting in the Gemma Scope SAEs. [...] we find two encoder latents [...] which align with the "L" starting letter probe. Inspecting max activating examples, we see latent 7112 activates on tokens starting with lowercase "l", while 7657 activates on tokens starting with uppercase "L".
```

> [!notation]
> - $\tau$ — the threshold rise in F1 between two $k$-sparse probes that the paper counts as a feature split.

## Method

The dictionaries are the Gemma Scope residual-stream sparse autoencoders of Gemma-2-2B, applied to the residual-stream activations at the token position of an in-context prompt of the first-letter task. A logistic-regression probe is trained on the activations for each letter, and the latents whose encoder directions have the highest cosine similarity with it are inspected. Splitting is measured by training $k$-sparse probes for $k$ from 1 to 15, with an $\ell_1$ coefficient of 0.01, and counting a rise in F1 of more than $\tau = 0.03$ between $k$ and $k+1$ as a split.

## Remarks

The statement is about the one pair of latents that the paper inspects, not about every feature of the dictionary: the paper reports the L latents because they show the phenomenon, and it does not count how many of the narrow dictionary's latents split. The threshold $\tau = 0.03$ is the paper's choice, made after inspecting the F1 curves of a split and of a feature that does not split.

The paper does not report how the Gemma Scope autoencoders were trained, so the algorithm and the initialization of the autoencoder are left unreported here. It also does not report the corpus from which the prompts of the first-letter task are drawn.
