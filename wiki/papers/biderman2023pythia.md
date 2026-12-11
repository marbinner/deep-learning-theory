---
type: paper
title: "Pythia: A Suite for Analyzing Large Language Models Across Training and Scaling"
authors: [Stella Biderman, Hailey Schoelkopf, Quentin Anthony, Herbie Bradley, Kyle O'Brien, Eric Hallahan, Mohammad Aflah Khan, Shivanshu Purohit, USVSN Sai Prashanth, Edward Raff, Aviya Skowron, Lintang Sutawika, Oskar van der Wal]
year: 2023
venue: "Proceedings of the 40th International Conference on Machine Learning (ICML 2023)"
arxiv: "2304.01373"
summary: Introduces Pythia, a suite of 16 decoder-only language models from 70M to 12B parameters in two suites, one trained on the Pile and one on a deduplicated copy, each in a fixed data order, with 154 released checkpoints per model.
review: draft
---

## What it shows

- Introduces Pythia, a suite of 16 decoder-only autoregressive language models in eight sizes from 70M to 12B parameters: one suite of eight trained on the Pile and one on a near-deduplicated copy of it, with all models of a suite trained on the same data in the same order.
- Releases 154 checkpoints per model (initialization, ten log-spaced early checkpoints and 143 evenly spaced ones) and a tool that reconstructs the exact training dataloader, so that the data seen up to a checkpoint can be read out.
- Trains every model for 299,892,736,000 tokens with Adam, a batch of 2,097,152 tokens (1,024 sequences of 2,048 tokens), a cosine learning-rate decay to a tenth of the maximum and a warmup of the first 1% of steps, in fp16, with the GPT-NeoX library.
- Describes the architecture as following GPT-3 with fully dense attention, rotary position embeddings, attention and feed-forward computed in parallel, untied input and output embeddings and Flash Attention.
- Reports case studies on gender bias, on memorization as a Poisson point process, and on the emergence of a correlation between task accuracy and pretraining term frequency after 65,000 steps in models of 2.8B parameters and more.

## Limits

- The suite is English only and is intended for research; the paper does not aim at state-of-the-art benchmark performance.
- Each size is trained once, so the suite does not measure the variation across random seeds (Appendix F.2).
- The case studies report the behaviour of these models on the benchmarks and checkpoints named in each section, and the paper does not claim that the findings hold for other model suites or other data.
