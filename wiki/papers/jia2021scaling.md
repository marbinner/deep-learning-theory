---
type: paper
title: "Scaling Up Visual and Vision-Language Representation Learning With Noisy Text Supervision"
authors: ["Chao Jia", "Yinfei Yang", "Ye Xia", "Yi-Ting Chen", "Zarana Parekh", "Hieu Pham", "Quoc V. Le", "Yunhsuan Sung", "Zhen Li", "Tom Duerig"]
year: 2021
venue: "International Conference on Machine Learning 2021"
arxiv: "2102.05918"
summary: A dual-encoder trained with a contrastive loss on over one billion unfiltered image alt-text pairs shows that the scale of the corpus makes up for its noise, reaching state-of-the-art zero-shot classification and image-text retrieval.
review: draft
---

## What it shows

- A dual-encoder trained with a contrastive loss on a noisy corpus of over one billion image alt-text pairs, obtained without expensive filtering or post-processing, learns to align visual and language representations (Section 1).
- The scale of the corpus makes up for its noise and leads to state-of-the-art representations even with a simple learning scheme: strong ImageNet and VTAB transfer, zero-shot classification, and state-of-the-art Flickr30K and MSCOCO retrieval (Section 1, Sections 4–5).
- An ablation study over model architectures (backbone sizes, embedding dimensions, in-batch negatives, temperature) and over training-set size and quality, including noisy ALIGN data and cleaned CC-3M at the same size of 3M pairs (Section 6, Tables 8–10).

## Limits

- The noise of the corpus is the noise of web alt-text in the paper's own sense — alt-texts that are irrelevant to the image or malformed, after frequency-based filtering of shared, rare-token and length-extreme texts (Section 3) — not a permutation of pairs within a category; the source does not report a noise fraction.
- The claim that scale makes up for noise is an empirical observation at the scale of one billion pairs, not a bound or a threshold (Section 1).
- The source does not study the case of mismatched pairs that share a coarse category with their anchor.