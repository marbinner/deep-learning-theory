---
type: open-problem
summary: "What masking pattern forces a predictor to infer global structure when nearby observations already predict most missing values?"
home: "[[Open problems]]"
prerequisites: ["[[Masked reconstruction objective]]", "[[Masking ratio]]"]
status: open
review: draft
---

> [!open]
> When nearby visible entries already predict most of the missing entries of an input, which masking pattern forces a masked predictor to infer a global latent structure instead, and how do the masking ratio, the size of the masked units, and the diversity of masks across presentations control that transition?

## The question

**Editorial framing of this page.** The callout above states the page's open question; no conjecture note is embedded for it, and the page does not attribute this wording as a conjecture to any cited paper.

[[he2022masked]] reports that images have heavy spatial redundancy — a missing patch can be recovered from neighboring patches with little high-level understanding — and states that random patch sampling with a high masking ratio largely eliminates redundancy and creates a task that cannot easily be solved by extrapolation from visible neighboring patches ([[A high random masking ratio removes spatial redundancy in masked image reconstruction]]).

[[kong2023understanding]] formulates a hierarchical latent-variable model of images, states two identifiability theorems, and shows how the masking ratio and patch size affect which latent variables are recovered, with extremely large or small masking ratios leading to low-level representations ([[Each mask selects a minimal shared latent variable set]]; [[Masked-autoencoder encoders identify the shared latent variables]]; [[Masking ratio and patch size change the abstraction level of masked-autoencoder representations]]).

[[medinamoreira2026hidden]] studies a high-dimensional spiked model with heterogeneous coordinate noise and states a proved linear recovery result, a replica weak-signal prediction about the number of masks per sample, and an empirical comparison of mask resampling without stochastic cropping or flipping ([[Masked linear reconstruction recovers a latent direction that PCA misses]]; [[Mask diversity lowers the weak-signal recovery threshold of masked reconstruction]]; [[Mask resampling improves downstream accuracy without image augmentation]]).

[[zhang2021inductive]] models a sequence as a Gaussian graphical model with a shared latent variable and studies masked regression of each coordinate from the others ([[Masked regression recovers the latent-variable regression subspace]]).

## What is known

The embedded statements below come from [[kong2023understanding]], [[medinamoreira2026hidden]], [[he2022masked]] and [[zhang2021inductive]]. Each statement carries its own setting, and the article's table by setting collects them from their properties.

### Masks select shared latent variables in a hierarchy

The two identifiability theorems of [[kong2023understanding]] concern a fixed mask and an exact optimum of the masked reconstruction objective under its stated assumptions; the third statement reports the paper's masking-ratio and patch-size experiments on ImageNet-1K with ViT-Base.

![[Each mask selects a minimal shared latent variable set]]

![[Masked-autoencoder encoders identify the shared latent variables]]

![[Masking ratio and patch size change the abstraction level of masked-autoencoder representations]]

The first two statements hold under the hierarchical latent-variable data-generating process recorded in [[Hierarchical latent-variable data-generating process]], where observable blocks have no direct edges between them and every variable is generated from its parents by an invertible function, together with the encoder-decoder invertibility condition in [[Invertible masked-autoencoder encoder and decoder]]. The third statement records the reconstruction metrics and linear-probing results in its note.

### The masked objective and the diversity of masks

[[medinamoreira2026hidden]] distinguishes static masking, where each sample is assigned one random mask reused throughout training, from dynamic masking, where the mask is independently resampled each time a sample is used during pretraining, and studies a fixed collection of masks per sample between those extremes (Section 2).

![[Masked linear reconstruction recovers a latent direction that PCA misses]]

![[Mask diversity lowers the weak-signal recovery threshold of masked reconstruction]]

![[Mask resampling improves downstream accuracy without image augmentation]]

The first statement is a proved recovery result in a linear single-unit autoencoder under the assumptions recorded in its note. The second is a replica prediction about the weak-signal recovery threshold. The third compares static and resampled masks on CIFAR-10 CNN autoencoders and ImageNet-100 ViT-Base under the pretraining protocol without stochastic cropping or flipping recorded in its note.

### Local redundancy in masked image reconstruction

[[he2022masked]] introduces an asymmetric masked autoencoder, motivates random patch masking with a high masking ratio by the heavy spatial redundancy of images, and reports a masking-ratio ablation on ImageNet-1K with a ViT (Section 3, Figure 5 and Appendix A.1).

![[A high random masking ratio removes spatial redundancy in masked image reconstruction]]

The statement records the random patch sampling procedure and the masking-ratio ablation of [[he2022masked]].

### Masked regression and latent factors in language

[[zhang2021inductive]] analyzes masked regression in a Gaussian graphical model with a shared latent variable and sparse direct dependencies among observed coordinates (Section 4.1).

![[Masked regression recovers the latent-variable regression subspace]]

The paper says masked regression is similar to the two-step process of first recovering the latent variable from the other coordinates and then predicting the held-out coordinate (Section 4.1), and the proposition is stated for full-rank conditional covariance in its note.

## What a solution would have to show

**Editorial framing of this page.** The page states no separate criterion beyond the open question in the callout above; the embedded results are stated in the settings recorded in their notes.

## Approaches tried

**Hierarchical latent-variable identifiability and masked-autoencoder experiments** ([[kong2023understanding]]). The paper models images with a directed acyclic graph of observable pixel blocks and latent variables, proves identifiability of the shared latent variables selected by a mask under its assumptions, and studies the effect of masking ratio and patch size on ImageNet-1K with a ViT-Base masked autoencoder (Sections 2–3 and Appendix C). The experiments report reconstruction similarities, attention visualizations, linear separability, linear probing, robustness and transfer (Sections 3.1–3.5 and Appendix C).

**A solvable spiked model of masked reconstruction and mask resampling** ([[medinamoreira2026hidden]]). The paper analyzes masked and unmasked reconstruction in a high-dimensional spiked model with heterogeneous coordinate noise, proves that linear dynamic masked reconstruction recovers the latent direction where PCA fails under its stated conditions (Theorem 3.1), derives a weak-signal threshold through replica calculations (Eq. (7), Section 4 and Appendix D), and tests mask resampling on CIFAR-10 CNNs, ImageNet-100 ViT-Base and a BERT-Medium pilot (Section 5 and Appendix H). The paper reports that it establishes the masked-prediction benefit rigorously in the linear model and quantifies mask resampling through replica calculations that agree with simulations (Section 6).

**Spatial redundancy and the high masking ratio in images** ([[he2022masked]]). The paper introduces the asymmetric masked autoencoder, motivates random patch masking with a high masking ratio by the heavy spatial redundancy of images, and reports a masking-ratio ablation on ImageNet-1K with a ViT (Section 3, Figure 5 and Appendix A.1).

**Gaussian graphical models and masked regression** ([[zhang2021inductive]]). The paper sets up a Gaussian graphical model with a shared latent variable affecting all coordinates and sparse dependencies among observed variables, defines masked regression of each coordinate from the others, proves that masked regression recovers the two-stage latent-variable regression subspace up to an off-diagonal covariance error (Proposition 1, Section 4.1), and studies conditional mutual information and unsupervised parsing (Sections 4–5).
