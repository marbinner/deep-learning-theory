---
type: paper
title: "Vision Transformers Need Registers"
authors: [Timothée Darcet, Maxime Oquab, Julien Mairal, Piotr Bojanowski]
year: 2024
venue: "International Conference on Learning Representations (ICLR) 2024, as listed on the ICLR virtual site"
arxiv: "2309.16588"
summary: Identifies high-norm outlier tokens in vision transformers, in low-information background patches of large models trained long, probes what they hold, and removes them by appending learnable register tokens.
review: draft
---

## What it shows

- Identifies the artifact: in the attention maps of DINOv2, DeiT-III and OpenCLIP vision transformers, peaky outliers correspond to tokens whose norm at the output is about ten times that of other tokens, a small fraction of the sequence (2.37% in DINOv2 ViT-g/14, above a cutoff of 150), appearing around the middle layers and only after one third of training and only in the three largest model sizes (Tiny to Huge) studied.
- Locates them: high-norm tokens appear on patches very similar to their neighbours — uniform background areas that carry redundant information.
- Probes them: linear probes read much less position and much less of the patch's pixels from high-norm tokens than from normal ones, while a classifier trained on a single high-norm token as the whole image representation reaches ImageNet accuracy 69.0 against 65.8 for a normal token and 86.0 for the `[CLS]` token (Table 1): the outlier tokens hold global information and have dropped their local information.
- Hypothesises that large, sufficiently trained models learn to recognise redundant tokens and recycle them to store, process and retrieve global information, and proposes appending learnable register tokens to the input, discarded at the output.
- Shows the fix: models trained with registers have no large-norm output tokens under DINOv2, OpenCLIP and DeiT-III recipes, no regression on ImageNet, ADE20k or NYUd linear probing — DINOv2 84.3 to 84.8 top-1 — and the artifacts vanish with at least one register; object discovery (LOST) on DINOv2 and DeiT-III features improves from 35.3 to 55.4 corloc on VOC 2007, while on OpenCLIP features the performance is slightly worse with registers, 37.1 against 38.8 (Table 3).

## Limits

The paper cannot say which aspects of training cause the artifacts: "we have not been able to fully determine which aspects of the training led to the appearance of artifacts in different models", with the pre-training paradigm, model size and training length all playing a part. The reading of the outlier tokens as storing global information is an interpretation of the probing results, and the cutoff of 150 for "high-norm" is hand-picked and varies across models. The evaluation is on vision transformers trained with three recipes; DINO shows no artifacts, and the paper calls DINO the exception.
