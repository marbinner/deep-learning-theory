---
type: paper
title: "PaliGemma: A versatile 3B VLM for transfer"
authors: [Lucas Beyer, Andreas Steiner, André Susano Pinto, Alexander Kolesnikov, Xiao Wang, Daniel Salz, Maxim Neumann, Ibrahim Alabdulmohsin, Michael Tschannen, Emanuele Bugliarello, Thomas Unterthiner, Daniel Keysers, Skanda Koppula, Fangyu Liu, Adam Grycner, Alexey Gritsenko, Neil Houlsby, Manoj Kumar, Keran Rong, Julian Eisenschlos, Rishabh Kabra, Matthias Bauer, Matko Bošnjak, Xi Chen, Matthias Minderer, Paul Voigtlaender, Ioana Bica, Ivana Balazevic, Joan Puigcerver, Pinelopi Papalampidi, Olivier Henaff, Xi Xiong, Radu Soricut, Jeremiah Harmsen, Xiaohua Zhai]
year: 2024
venue: "arXiv preprint"
arxiv: "2407.07726"
summary: The technical report of PaliGemma, an open vision-language model built from the SigLIP-So400m image encoder and the Gemma-2B language model, with its architecture, its stages of pretraining and its transfer to many vision-language tasks.
review: draft
---

## What it shows

- PaliGemma is an open vision-language model of under 3 billion parameters, the composition of three parts: the SigLIP ViT-So400m image encoder, contrastively pretrained with the sigmoid loss; the Gemma-2B v1.0 pretrained checkpoint, a decoder-only language model; and a linear layer, zero-initialized, that projects the image tokens into the width of Gemma's token embeddings so that they can be concatenated with them.
- The image is always resized to a square of 224, 448 or 896 pixels, which gives 256, 1024 or 4096 image tokens; the image tokens come first in the input, and the model has full unmasked attention over the image and the task prefix, and an autoregressive mask over the suffix it generates.
- Training has four stages: the two unimodal components are used as released checkpoints, then the whole model, with nothing frozen, is pretrained on a mixture of multimodal tasks for 1 billion examples at 224 pixels and a text length of 128 tokens, then continued at 448 pixels for 50 million and at 896 pixels for 10 million examples with a text length of 512, and then transferred to individual tasks by fine-tuning all parameters.
- Stage 1 sees slightly less than 350 billion tokens and the two Stage 2 runs together about 90 billion; the model is trained on Cloud TPUv5e in the big_vision codebase, with the parameters and the optimizer state kept in float32 and a measured model FLOPS utilisation of 55%.
- Pretraining runs on one continuous rsqrt curve over all the stages, chained without decaying the learning rate between them, with a slow linear warm-up for the image encoder, and the report recommends transferring with a cosine schedule with a short warm-up decaying to zero.
- 1024 location tokens for binned normalized image coordinates and 128 codewords of a referring-expression segmentation VQ-VAE are added to Gemma's vocabulary; the report compares initializing them with the standard small Gaussian noise (σ=0.02) against matching the average of the pretrained embeddings plus small noise (AvgEmb), and finds the standard strategy gives significantly better Stage1 perplexities at the end of pretraining and better transfer to the tasks that use the new tokens, the AvgEmb gain vanishing after a thousand steps.
- After transfer PaliGemma reaches, among others, CIDEr 141.9 ±0.3 on COCO captions and 83.2 ±0.4 accuracy on VQAv2 at 224 pixels, 78.7 mean intersection over union on RefCOCO (testA) and 76.1 on RefCOCO+ (testA) at 896 pixels, and 47.3% paired accuracy on MMVP, which the report notes is above GPT4-V's 38.7% and Gemini's 40.7%.
- The report states no exact parameter count per component, giving only the approximate "400 M SigLIP and the 2 B Gemma models" it combines into the sub-3 B VLM, and states no vocabulary size, no context length, no optimizer, no batch size and no precision of training beyond the float32 of the parameters and the optimizer state.

## Limits

- The report gives the number of tokens of each stage, not a total, and gives no batch size for pretraining: Section 3.2.6 states the tokens of Stage 1 and of the two Stage 2 runs and the time on TPUv5e-256, and the only batch size it gives is the one of an ablation of the transfer, `bs=256` (Section 6.2).
- It states no query-key normalization and says nothing about a reasoning mode or about predicting more than the next token; Section 7 notes only that interpolating the rotary position indices of the image tokens for Stage 2 gave no benefit.
- The pretraining datasets are only partly public: Section 3.2.6 says that some of them remain private, and the model card of the released weights names the mixture.
- The paper is a report on an empirical model and contains no theorem.
