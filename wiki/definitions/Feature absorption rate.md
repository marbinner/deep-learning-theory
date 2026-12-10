---
type: definition
kind: quantity
summary: The fraction of the tokens a probe classifies correctly on which the dictionary's latents for the feature all fail to fire and a single other, probe-aligned latent carries the feature instead.
source: "[[chanin2024absorption]]"
locator: "Section 5.3, Measuring feature splitting and feature absorption"
review: draft
---

The **feature absorption rate** of a sparse autoencoder dictionary for a feature is the number of tokens on which the feature is absorbed, divided by the number of true positives of a linear probe for the feature. A token counts as absorbed when every latent that the dictionary devotes to the feature, its feature splits, fails to fire on it, and one other latent has the most negative ablation effect on the task, is aligned with the probe, and leads the second largest ablation effect by at least 1.0.

```quote
We quantify the extent to which feature absorption occurs with the metric feature absorption rate. We first find $k$ feature splits for a first-letter feature using a k-sparse probe. We then find false-negative tokens that all $k$ feature-split SAE latents fail to activate on, but which the LR probe correctly classifies, and run an integrated-gradients ablation experiment on those tokens. The ablation effect finds the most causally important SAE latents for the spelling of that token. If the SAE latent receiving the largest negative magnitude ablation effect has a cosine similarity with the LR probe above $0.025$, and is at least $1.0$ larger than the latent with the second highest ablation effect, we say that feature absorption has occurred. [...] We then calculate feature absorption rate as:

$$\mathtt{absorption\_rate}=\frac{\mathtt{num\_absorptions}}{\mathtt{lr\_probe\_true\_positives}}$$
```

## Remarks

The quantity is defined for a task on which a linear probe can be trained and an ablation can be run on a single token, which in the paper is the first-letter task. Its two thresholds, a cosine similarity of 0.025 and a lead of 1.0 in the ablation effect, are the paper's choices, made after inspecting the data.

The paper says the quantity is a conservative under-estimate: it counts a token only when a single latent dominates the ablation effect and the feature's latents do not fire at all, so it does not count several latents that absorb together or a feature whose latents fire weakly. Appendix A.13 of the paper describes variants that would count those cases.
