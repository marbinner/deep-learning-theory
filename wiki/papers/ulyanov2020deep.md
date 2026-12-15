---
type: paper
title: Deep Image Prior.
authors: [Dmitry Ulyanov, Andrea Vedaldi, Victor Lempitsky]
year: 2020
venue: International Journal of Computer Vision
arxiv: "1711.10925"
doi: 10.1007/s11263-020-01303-4
summary: Shows that an untrained convolutional generator fitted to a single degraded image acts as a handcrafted image prior for denoising, super-resolution and inpainting.
review: draft
---

## What it shows

The paper proposes the deep image prior: a generator network with randomly initialized parameters, applied to a fixed random input tensor, is fitted to one degraded image by minimizing a task-dependent data term over its parameters. It reports experiments on denoising, super-resolution, inpainting, natural pre-image, activation maximization, image enhancement and flash-no-flash reconstruction. The central observation is that the optimization reaches a natural image, or the same image with noise, much faster than randomly permuted pixels or white noise, although it can eventually fit noise.

The source also reports that different generator architectures produce different results: an hourglass architecture outperforms a U-Net and a ResNet on a real-noise denoising benchmark, and deeper architectures with fewer skip connections work better for inpainting. The paper offers an interpretation of the prior as high impedance to noise and as a handcrafted structural prior, and says that the slowness of the iterative optimization and the inability to match or exceed the results of problem-specific methods are the two main limitations for practical use.

## Limits

The findings are empirical, on a small number of images and benchmarks, and the paper gives no theorem about why the architecture favours natural images. The authors state explicitly that their interpretation of why the prior emerges is a speculation, and their results are below trained task-specific networks on super-resolution. The samples from the prior are loose visualizations rather than a proper probability distribution on images.
