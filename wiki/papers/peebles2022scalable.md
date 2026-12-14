---
type: paper
title: "Scalable Diffusion Models with Transformers"
authors: [William Peebles, Saining Xie]
year: 2023
venue: "2023 IEEE/CVF International Conference on Computer Vision (ICCV)"
arxiv: "2212.09748"
doi: 10.1109/ICCV51070.2023.00387
summary: "Replaces the U-Net backbone of latent diffusion models with a transformer on latent patches and shows that its FID on class-conditional ImageNet falls steadily as forward-pass Gflops grow."
review: draft
---

## What it shows

- Replaces the convolutional U-Net backbone of latent diffusion models with a transformer operating on latent patches (DiT), faithful to the ViT block design, and compares four ways of injecting the timestep and class conditioning: in-context tokens, cross-attention, adaptive layer norm (adaLN) and adaLN-Zero; adaLN-Zero gives the lowest FID at every stage of training and is the most compute-efficient (Section 3.2, Section 5, Figure 5).
- Reports that forward-pass Gflops, not parameter counts, track sample quality: across the four configurations (S, B, L, XL) and the three patch sizes (8, 4, 2), FID-50K at 400K steps correlates strongly and negatively with model Gflops (Section 5, Figures 6 and 8).
- Reports that DiT-XL/2, trained for 7M steps at $256\times 256$ resolution on class-conditional ImageNet, outperforms all prior diffusion models with an FID-50K of 2.27 under classifier-free guidance (Section 5.1, Table 2), and that a DiT-XL/2 trained for 3M steps at $512\times 512$ improves the previous best FID from 3.85 to 3.04 (Section 5.1, Table 3).

## Limits

- The scalability finding is empirical: it is measured on ImageNet at two resolutions over twelve configurations, and the paper states no theory of why Gflops predict FID.
- The parameter counts and Gflops it reports exclude the VAE, which it counts separately at 84M parameters (Table 4).
