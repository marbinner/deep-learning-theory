---
type: paper
title: "What matters when building vision-language models?"
authors: [Hugo Laurençon, Léo Tronchon, Matthieu Cord, Victor Sanh]
year: 2024
venue: "Advances in Neural Information Processing Systems 37"
arxiv: "2405.02246"
doi: 10.52202/079017-2789
summary: "Compares vision-language model design choices in controlled experiments and builds Idefics2, an 8-billion-parameter open model that couples a SigLIP encoder with a Mistral-7B decoder through a perceiver resampler."
review: draft
---

## What it shows

- Abstract and Section 1: the design decisions of vision-language models are often unsupported, and the paper compares them in controlled experiments; its findings drive the build of Idefics2, an 8-billion-parameter vision-language model whose base, instructed and chat versions it releases with the training data.
- Section 3: the fully autoregressive architecture, in which the visual tokens enter the language model's sequence, outperforms the cross-attention architecture, though it needs modifications to the optimization procedure for stable training.
- Section 3.3: a perceiver resampler as trainable pooling of the vision encoder's hidden states raises the average score by 8.5 points and cuts the visual tokens per image from 729 to 64; no gain comes from more than 64 visual tokens.
- Section 3.3: passing patches to the vision encoder without resizing or changing the aspect ratio, with interpolated positional embeddings and LoRA on the encoder, keeps downstream performance while allowing images at the resolution they need.
- Section 3.4: splitting each image into 4 crops plus the original at instruction fine-tuning lets the same weights serve standalone images at 64 visual tokens and the augmented ones at 320.
- Section 4.1: Idefics2 is initialized from SigLIP-SO400M and Mistral-7B-v0.1 and pre-trained in two stages on OBELICS interleaved documents, image-text pairs with LAION COCO synthetic captions, and PDF documents (OCR-IDL, PDFA, Rendered Text), at a learning rate of $10^{-4}$, a global batch of 2,048 and around 2 epochs, about 1.5 billion images and 225 billion text tokens.
- Section 4.2: instruction fine-tuning uses DoRA with NEFTune embedding noise on The Cauldron, a collection of 50 vision-language datasets, plus text-only instruction datasets, with the loss computed only on the answer tokens.
- Section 4.3: the instructed model is further fine-tuned for a few hundred steps on LLaVA-Conv and ShareGPT4V to give the chatty version, which blind human evaluations prefer in many interactions.

## Limits

- The findings are measured on the benchmarks the paper reports (MMMU, MathVista, TextVQA, DocVQA, MMBench and others); the paper does not claim a general law for how a design choice affects performance outside its experiments.
- The training data and the compute of the pre-training are not released at the scale used; the paper releases the models and The Cauldron, and the pre-training mix is described but only partly public (OBELICS, PMD, LAION COCO captions, OCR-IDL, PDFA, Rendered Text).
- The paper's numbers for the language backbone come from the released checkpoints and their configuration; the report itself states the backbone only by name, SigLIP-SO400M and Mistral-7B-v0.1.