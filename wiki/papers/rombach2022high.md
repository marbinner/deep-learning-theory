---
type: paper
title: "High-Resolution Image Synthesis with Latent Diffusion Models"
authors: [Robin Rombach, Andreas Blattmann, Dominik Lorenz, Patrick Esser, Björn Ommer]
year: 2022
venue: "CVPR 2022"
arxiv: "2112.10752"
aliases: ["LDM paper", "latent diffusion paper"]
summary: "The latent diffusion paper: diffusion models trained in the latent space of a pretrained autoencoder, conditioned through cross-attention on the time-conditional U-Net backbone."
review: draft
---

## What it shows

- Diffusion models are applied in the latent space of pretrained autoencoders, which reaches a near-optimal point between complexity reduction and detail preservation (Abstract; Sections 1, 3.1).
- The autoencoder of the first stage is trained by a combination of a perceptual loss and a patch-based adversarial objective, with the encoder downsampling the image by a factor $f$, and two regularizations are studied, a low-weighted KL term towards a standard normal and a vector-quantization layer (Section 3.1, Appendix D).
- The neural backbone of the model is a time-conditional U-Net, trained on a reweighted variant of the variational lower bound that mirrors denoising score matching (Section 3.2).
- Conditioning is implemented by augmenting the U-Net backbone with a cross-attention mechanism, a domain-specific encoder projecting the conditioning input to an intermediate representation that is mapped into the intermediate layers of the U-Net (Section 3.3).
- For text-to-image synthesis the paper trains a 1.45B-parameter KL-regularized LDM conditioned on language prompts on LAION-400M, with a BERT tokenizer and a transformer conditioner mapped into the U-Net via (multi-head) cross-attention (Section 4.3.1).
- Classifier-free diffusion guidance greatly boosts sample quality of the text-to-image model (Section 4.3.1).

## Limits

- The paper does not describe the Stable Diffusion checkpoints: it introduces the latent diffusion models and the text-to-image model trained on LAION-400M, and the Stable Diffusion repository builds on it with a frozen CLIP ViT-L/14 text encoder and 512x512 training on a subset of LAION-5B.
- The 1.45B parameter count is the paper's for its LAION-400M text-to-image model, not for the released Stable Diffusion checkpoints.
- The paper states no parameter count for the released checkpoints, no licence, and no release date.
