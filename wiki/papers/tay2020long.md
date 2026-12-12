---
type: paper
title: "Long Range Arena: A Benchmark for Efficient Transformers"
authors: [Yi Tay, Mostafa Dehghani, Samira Abnar, Yikang Shen, Dara Bahri, Philip Pham, Jinfeng Rao, Liu Yang, Sebastian Ruder, Donald Metzler]
year: 2021
venue: "International Conference on Learning Representations (ICLR) 2021"
arxiv: "2011.04006"
summary: "Introduces Long Range Arena, a benchmark of six sequence tasks with inputs from 1K to 16K tokens, on which efficient Transformer models are compared."
review: draft
---

## What it shows

- Introduces Long-Range Arena (LRA), a benchmark of tasks whose sequences range from 1K to 16K tokens, covering text, natural and synthetic images, and mathematical expressions that require similarity, structural and visual-spatial reasoning (Abstract).
- Defines six tasks: Long ListOps, a ten-way classification of hierarchically structured sequences of up to 2K tokens; byte-level text classification of IMDb reviews at a fixed length of 4K; byte-level document retrieval on the ACL Anthology Network, two documents of 4K tokens each; image classification on gray-scale CIFAR-10 flattened to 1,024 pixels; Pathfinder, a binary decision on a 32 × 32 image; and Path-X, the same task at 16K pixels, or 128 × 128 images (Section 2.2).
- Compares the vanilla Transformer, a local-attention baseline and a set of efficient Transformer models, among them Sparse Transformers, Longformer, Linformer, Reformer, Sinkhorn Transformers, Synthesizer, BigBird, Linear Transformer and Performer, under a set of fixed hyperparameters (Sections 3.1 and 3.2).
- Reports that the tasks are difficult for every model, that no model is best on every task — BigBird has the best average across the five tasks, while Performer and Linear Transformer are strong on some tasks and lowered by ListOps — and that all models fail Path-X, at best reaching 50% (Sections 3.3 and 3.5, Table 1).
- Reports efficiency benchmarks on byte-level text classification at sequence lengths from 1K to 4K: Performer is the fastest at 5.7 times the vanilla Transformer at 4K, Linformer has the smallest memory footprint at 0.99 GB per TPU device against 9.48 GB at 4K, and Reformer is the slowest (Section 3.4, Table 2).

## Limits

- The paper states that the results are not meant to be a final authoritative document on which efficient Transformer is the best, because a perfectly fair evaluation is almost impossible and the models were run with a fixed set of hyperparameters rather than tuned one by one (Section 3.2).
- Path-X is kept in the suite but left out of the average score, since no model learns it and the paper says it has no impact on relative performance (Table 1).
- The benchmark is encoder-only in its tasks and puts pretraining out of scope; the paper also excludes data augmentation (Section 2.1).
- Sparse Transformer and Longformer are not benchmarked for speed, because they were implemented with an equivalent mask rather than their own kernels (Appendix B.2).
