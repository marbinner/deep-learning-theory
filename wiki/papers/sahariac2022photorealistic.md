---
type: paper
title: "Photorealistic Text-to-Image Diffusion Models with Deep Language Understanding"
authors:
  - Chitwan Saharia
  - William Chan
  - Saurabh Saxena
  - Lala Li
  - Jay Whang
  - Emily Denton
  - Seyed Kamyar Seyed Ghasemipour
  - Burcu Karagol Ayan
  - S. Sara Mahdavi
  - Rapha Gontijo Lopes
  - Tim Salimans
  - Jonathan Ho
  - David J Fleet
  - Mohammad Norouzi
year: 2022
venue: "Advances in Neural Information Processing Systems 35 (NeurIPS 2022)"
arxiv: "2205.11487"
doi: 10.52202/068431-2643
summary: "Introduces Imagen, a text-to-image diffusion cascade with a frozen T5-XXL text encoder and three U-Net diffusion models, and classifier-free guidance with dynamic thresholding; reaches a zero-shot FID of 7.27 on COCO."
review: draft
---

## What it shows

- Imagen generates 1024 x 1024 images from text with a cascade of three diffusion models: a base model synthesises 64 x 64 images from a frozen T5-XXL text embedding, and two super-resolution models take it to 256 x 256 and 1024 x 1024, each conditioned on the same text embeddings by cross attention.
- Scaling the text encoder improves sample quality much more than scaling the image diffusion model: the T5-XXL encoder yields the best results among the encoders tried, and scaling the frozen encoder gives more improvement than scaling the U-Net from 300M to 2B parameters (Section 4.4, Figure 4; Appendix D.3).
- Imagen samples with classifier-free guidance at a guidance weight of 1.35 for the base model and 8.0 for the super-resolution models (Table 1 caption), and with dynamic thresholding, which the paper finds gives significantly better photorealism and image-text alignment over static or no thresholding, especially at large guidance weights (Section 2.3, Section 4.4).
- On MS-COCO, Imagen reaches a zero-shot FID-30K of 7.27, the best among the compared models (Table 1), and raters find its samples to be on par with the COCO ground truth in image-text alignment (Table 2 and its text).
- The paper does not release code or a public demo, citing the potential of generative methods for malicious purposes and the concerns of social and cultural exclusion and bias that its training data raise (Section 6).

## Limits

- The paper's own Limitations section names biases in its training data — several hundred million image-text pairs, of which around 400M from the publicly available LAION dataset and the rest internal — the audit of LAION-400M that uncovered pornographic imagery, racist slurs and harmful social stereotypes, and the decision not to release the model for public use.
- The paper reports no in-depth human evaluation of toxicity or bias; its own small-scale internal assessments, which it reports, found a degradation in fidelity for images depicting people and preliminary evidence of social biases and stereotypes, and it leaves an in-depth empirical analysis of bias to future work.