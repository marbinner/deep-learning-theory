---
type: paper
title: "Janus-Pro: Unified Multimodal Understanding and Generation with Data and Model Scaling"
authors: ["Xiaokang Chen", "Zhiyu Wu", "Xingchao Liu", "Zizheng Pan", "Wen Liu", "Zhenda Xie", "Xingkai Yu", "Chong Ruan"]
year: 2025
venue: "arXiv preprint"
arxiv: "2501.17811"
doi:
summary: "Janus-Pro, a unified autoregressive model of multimodal understanding and text-to-image generation with decoupled visual encoding, at 1B and 7B sizes, larger than Janus with more data and a revised training strategy."
review: draft
---

## What it shows

- Introduces Janus-Pro, an enhanced version of Janus that keeps its architecture — visual encoding decoupled into an understanding pathway and a generation pathway feeding one autoregressive transformer — and improves it in three dimensions: the training strategy, the data and the model size (Abstract, Section 1, Section 2.1).
- Describes the architecture: the SigLIP encoder extracts semantic features from images for understanding and an understanding adaptor maps them into the input space of the language model; the vector-quantization tokenizer of LlamaGen turns images into discrete identifiers of a codebook of size 16,384 that downsample an image by a factor of 16, and a generation adaptor maps their embeddings into the same space; a randomly initialized prediction head predicts the image identifiers beside the language model's own head, and the whole model is autoregressive (Section 2.1, Section 3.1).
- Reports the revised training strategy over Janus: longer training in the first stage, where the adaptors and the image head are trained on ImageNet with the language model fixed, and in the second stage the dropping of ImageNet data in favour of ordinary text-to-image data, so that stage II trains directly on dense descriptions (Section 2.2).
- Reports the change of the data ratio of the third, supervised fine-tuning stage from 7:3:10 to 5:1:4 for multimodal, pure text and text-to-image data, which keeps the visual generation capability while improving multimodal understanding (Section 2.2).
- Reports the data scaling: about 90 million further samples of multimodal understanding data following DeepSeek-VL2, and about 72 million samples of synthetic aesthetic image data, at a 1:1 ratio of real to synthetic data in the unified pretraining stage (Section 2.3).
- Scales the language model from the 1.5B of Janus to 7B and reports that the convergence of both losses is faster at the larger size, which the paper reads as a further validation of the scalability of the approach (Section 2.4, Table 1).
- Gives the architecture of the two sizes in Table 1 (vocabulary 100K, embedding size 2048 and 4096, context window 4096, 16 and 32 attention heads, 24 and 30 layers) and the training hyper-parameters of the three stages in Table 2: learning rates $10^{-3}$, $10^{-4}$ and $4\times10^{-5}$ under a constant scheduler, weight decay 0, gradient clip 1.0, the AdamW optimizer with its two moment ratios as the table gives them, batch sizes 256, 512 and 128, and the data ratios of the three stages; the second stage is stopped early, at 270K steps (Section 3.1, Table 2).
- Reports 79.2 on MMBench, 87.4 on POPE, 1567.1 on MME-Perception, 72.1 on SEED, 62.0 on GQA, 41.0 on MMMU and 50.0 on MM-Vet for Janus-Pro-7B, and 0.80 overall on GenEval and 84.19 on DPG-Bench for text-to-image generation, against Janus and against task-specific models (Table 3, Table 4, Table 5, Section 3.3).

## Limits

The paper is a technical report on one model family. It gives no theorem and no ablation of the decoupling itself, which it takes from Janus: the architecture is stated to be the same as Janus's. The numbers of the architecture are given only for the language model — vocabulary, embedding size, context window, number of attention heads and number of layers — and no feed-forward width, no key-value head count, no head dimension and no parameter count of the whole model. It states no number of training tokens, only steps and batch sizes, and no precision. The comparisons of Tables 3 to 5 are aggregate benchmark scores against models of other developers; the paper's own account of why it does better is the decoupling of visual encoding (Section 3.3), and the paper contains no ablation of it. The report notes on arXiv that its text overlaps with that of the Janus report, arXiv:2410.13848, for which the wiki has no paper note.