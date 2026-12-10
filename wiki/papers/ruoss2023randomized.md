---
type: paper
title: "Randomized Positional Encodings Boost Length Generalization of Transformers"
authors: [Anian Ruoss, Grégoire Delétang, Tim Genewein, Jordi Grau-Moya, Róbert Csordás, Mehdi Bennani, Shane Legg, Joel Veness]
year: 2023
venue: "Proceedings of the 61st Annual Meeting of the Association for Computational Linguistics (Volume 2: Short Papers)"
doi: "10.18653/v1/2023.acl-short.161"
arxiv: "2305.16843"
summary: Trains transformers on positions sampled at random from a range far beyond the training length, which raises accuracy on longer test sequences by 12% on average across 15 algorithmic tasks.
review: draft
---

## What it shows

- Argues that a positional encoding trained on positions up to the maximum training length is out of distribution at every position beyond it, and proposes randomized positional encodings: at each training step, sample the length and then an ordered set of positions uniformly from a much larger range, once per batch, up to a maximum position far beyond the longest test sequence, and use those positions in any encoding scheme (Section 3).
- Evaluates 6000 models on 15 algorithmic reasoning tasks from the benchmark of Delétang et al., training on sequences of up to 40 tokens, testing on sequences of up to 500, and setting the maximum position to 2048; the randomized versions raise the average test accuracy over all unseen lengths by 12.0% and by up to 43.5% on one task (Section 4, Table 1).
- Reports that randomized relative encodings solve tasks that the unrandomized encodings do not, such as Reverse String and Missing Duplicate, and that the method leaves in-domain accuracy largely unchanged (Section 4, Appendix B).
- Reports that training the randomized relative encoding on sequences up to 40 tokens reaches above 90% test accuracy about 35.4 times faster than training the standard relative encoding on sequences up to 500 tokens (Section 4, Figure 2).

## Limits

The evaluation is on synthetic algorithmic reasoning tasks only, and the paper says whether the method transfers to natural language or to SCAN, COGS or the Long Range Arena is an open question. The maximum test length must be known in advance to choose the range of sampled positions, and the paper says a range much larger than the training and test lengths is unlikely to work because the model then sees too few repeated indices. The models are encoder-only transformers that output the whole answer at once from a padded input, not decoder-only models that generate it token by token. The paper says it isolates and ameliorates one failure mode, and that others, such as attention becoming less peaked at longer lengths, remain.
