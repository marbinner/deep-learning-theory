---
type: result
summary: The SAEBench metrics targeted probe perturbation and spurious correlation removal fail multiple reliability lenses at their canonical settings, and every other audited metric is noisier and less discriminative than the field assumes.
rigor: empirical
provenance: published
source: "[[chanin2026benchmarks]]"
locator: "Sections 1, 3, 4 and 5"
assumes: ["[[Residual stream activations of Gemma-2-2B]]", "[[Next-token prediction on text]]", "[[Sparse autoencoders are trained with a sparsity penalty]]"]
unreported: [architecture, initialization, regime]
architectures: ["[[Transformers]]"]
about: ["[[Causal cost of reconstruction error]]", "[[Evaluating sparse autoencoders]]"]
review: draft
---

An audit of the six SAEBench metrics that target overall SAE quality — sparse probing, the sae-probes variant, targeted probe perturbation (TPP), spurious correlation removal (SCR), automated interpretation and RAVEL — finds that TPP and SCR fail multiple reliability lenses at their canonical settings and should not be used to evaluate SAEs: TPP scores worse the more an SAE is trained, and SCR becomes negatively correlated with ground-truth quality at large numbers of ablated latents; on the synthetic panel SCR ranks the perfect oracle lower than 11 of the 35 trained SAEs even at the canonical 10. Every other audited metric is noisier and less discriminative than the field assumes: under reseeding on a fixed canonical Gemma Scope autoencoder, SCR has coefficient of variation 3–6% and TPP 16–39% at small numbers of ablated latents; the inter-checkpoint jitter of all metrics is much higher than that of the mean squared error; and for a panel of four Matryoshka variants that differ in one hyperparameter, only the four core reconstruction metrics, sae-probes ($k \in \{1, 5\}$) and RAVEL disentangle carry a between-variant signal distinguishable from chance. The sae-probes variant of sparse probing is the most reliable metric audited, but it still struggles to separate variants of the same architecture.

```quote
We find that two of these metrics, Targeted Probe Perturbation (TPP) and Spurious Correlation Removal (SCR), fail multiple lenses at their canonical settings and should not be used to evaluate SAEs. The other metrics show higher reseed noise and lower discriminability than the field assumes. The sae-probes variant of $k$-sparse probing is the most reliable metric we tested, but even sae-probes struggles to separate variants of the same SAE architecture. Our results show the field needs better SAE benchmarks.
```

## Method

The audit runs three lenses. Reseed noise: each SAEBench evaluation is run five times with different random seeds on a fixed canonical Gemma Scope JumpReLU autoencoder (residual stream layer 12 of Gemma-2-2B, width 65k), with activation caching disabled, so any score spread is pure metric noise; the coefficient of variation per metric and a minimum-reliable-difference threshold for single-seed comparisons are reported. Ground-truth correlation: autoencoders are trained on SynthSAEBench-16k, a synthetic model whose activations are sparse linear combinations of a known 16k-feature dictionary, and each proxy metric's score is compared with the computable ground-truth quality of the autoencoder (Spearman correlation with the ground-truth MCC and F1). Discriminability: two panels of autoencoders — a cross-architecture panel with deliberately large differences and a Matryoshka panel varying one hyperparameter across three training seeds — are snapshotted throughout training, and each metric's score variance is split into between-variant signal, training-seed randomness and snapshot jitter.

## Remarks

The statement is about the reliability of the metrics as measurements, not about the autoencoders they measure. The ground-truth lens covers one synthetic model, and autointerp and RAVEL cannot be tested under it because they require natural-language concepts or a real language model. The reseed-noise and discriminability results are for the panels and models the paper trains or takes from Gemma Scope. The paper's discussion lists three directions for the suite beyond the sae-probes design choices — more and more varied datasets per metric, more reliable internal probing steps, and reproducible latent selections that transfer across training runs — but it does not evaluate whether the reconstruction error itself is the right target for rare behaviors.