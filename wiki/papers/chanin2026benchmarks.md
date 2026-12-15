---
type: paper
title: "Are Sparse Autoencoder Benchmarks Reliable?"
authors: [David Chanin]
year: 2026
venue: "MechInterp workshop, ICML 2026 (poster)"
arxiv: "2605.18229"
summary: Audits the six SAEBench quality metrics by reseed noise, ground-truth correlation on synthetic SAEs, and discriminability across training, and finds two fail at their canonical settings while the rest are noisier than assumed.
review: draft
---

## What it shows

- Audits six SAEBench evaluations — sparse probing, the sae-probes variant, targeted probe perturbation (TPP), spurious correlation removal (SCR), automated interpretation and RAVEL — through three lenses: reseed noise on a fixed canonical Gemma Scope JumpReLU SAE (Gemma-2-2B layer 12, width 65k, five seeds), correlation with ground-truth quality on SAEs trained on the SynthSAEBench-16k synthetic model, and discriminability across training trajectories on cross-architecture and Matryoshka panels.
- Finds that TPP and SCR fail multiple lenses at their canonical settings: TPP scores worse the more an SAE is trained, and SCR becomes negatively correlated with ground-truth quality at large numbers of ablated latents (Spearman correlation $-0.31$ at 50 ablated latents and $-0.64$ at 500), ranking a perfect oracle lower than 11 of 35 trained SAEs even at the canonical 10; the author concludes these two metrics should not be used to evaluate SAEs.
- Finds that every other audited metric is noisier and less discriminative than the field assumes: SCR has coefficient of variation 3–6% and TPP 16–39% at small numbers of ablated latents under reseeding, the inter-checkpoint jitter of all metrics is much higher than that of MSE, and for the Matryoshka panel only the four core reconstruction metrics, sae-probes ($k \in \{1, 5\}$) and RAVEL disentangle carry a between-variant signal that is distinguishable from chance.
- Finds that the sae-probes variant of sparse probing is the most reliable metric audited — low reseed noise (coefficient of variation at most 0.3%) and a good job of differentiating the cross-architecture SAEs throughout training — but that it still struggles to separate variants of the same architecture; and that sparse probing itself saturates well before perfect ground-truth MCC, with in-sae single-feature accuracy above 0.99 at the canonical top-$k=16$ while the ground-truth MCC spans 0.56–0.79.

## Limits

The audit covers the six SAEBench metrics that target overall SAE quality; autointerp and RAVEL cannot be tested on synthetic ground truth because they require natural-language concepts or a real language model, so their validity lens is untested. The ground-truth lens uses one synthetic model (SynthSAEBench-16k) with a known 16k-feature dictionary, and the noise and discriminability results are for the specific panels and models the paper trains or takes from Gemma Scope. The paper's discussion lists three directions for the suite beyond the sae-probes design choices — more and more varied datasets per metric, more reliable internal probing steps, and reproducible latent selections that transfer across training runs — but it does not evaluate whether the reconstruction error itself is the right target for rare behaviors.