---
type: paper
title: "DenseFormer: Enhancing Information Flow in Transformers via Depth Weighted Averaging"
authors: [Matteo Pagliardini, Amirkeivan Mohtashami, François Fleuret, Martin Jaggi]
year: 2024
venue: "Advances in Neural Information Processing Systems 37 (NeurIPS 2024)"
arxiv: "2402.02622"
summary: Introduces DenseFormer, which puts a depth-weighted average of the outputs of all earlier transformer blocks before each block, and reports better perplexity than standard transformers of the same depth and speed.
review: draft
---

## What it shows

- Section 3, DenseFormer: after each transformer block, a Depth Weighted Average (DWA) module forms the input of the next block as a weighted average of the embedded input and the outputs of all blocks so far, with one learned weight per source. With $L$ the depth, the DWA weights are the only additional parameters, $\sum_{l=1}^{L}(l+1) = L(L+3)/2$ of them (Section 3.1).
- Section 3, initialization: the DWA weights start with the current block's weight at one and all others at zero, so the network starts as the standard transformer and the reduction is exact at that point.
- Sections 3.2-3.3: a dilation factor $k$ restricts each DWA module to the outputs of every $k$-th block, and a DWA period, written `p`, applies the module only after every `p` blocks; together they reduce the computational overhead by a factor of the dilation times the period, and the full DenseFormer is the case of both equal to one.
- Section 4, Table 1: on OpenWebText2 with 40{,}000 steps, a 48-block `1x1`-DenseFormer of 378.45 million parameters reaches perplexity 17.84 against 18.61 for the 48-block transformer, 17.94 for a 64-block transformer and 17.82 for a 72-block transformer; the 48-block `4x5`-DenseFormer reaches 17.87 at an inference speed of 5.72 batches per second against 4.08 for the 72-block transformer.
- Section 4, "Weighted skip-connections are insufficient": giving each skip connection of the standard transformer a learned gain gives 18.45 at 48 blocks, against 18.61 for the standard transformer and 17.84 for DenseFormer, so it does not give the improvement of DenseFormer at the same depth.
- Section 4.1, Table 2: on PG-19, a 24-block DenseFormer reaches perplexity 19.60 against 20.13 for the 24-block transformer, and a 48-block DenseFormer 18.43 against 18.94, while a 72-block transformer reaches 18.44.
- Section 5: the learned DWA weights put high weight on the current and immediately preceding blocks, give the input embedding a large weight that is positive in early layers and negative in later ones, and form an aggregation block near the final layers; the patterns are similar for 48 and 72 blocks and across seeds, and dropping more than $15\%$ of the smallest weights raises the perplexity sharply.
- Appendix B.4: the singular-value spectra of the attention, MLP and embedding matrices show no significant difference in rank between DenseFormer and the standard transformer.

## Limits

- The experiments are language models of 378 to 676 million parameters trained for $40$k steps on OpenWebText2, with PG-19 and longer sequences as further checks; the paper does not report runs at the scale of the 100-billion-parameter models its abstract mentions.
- The paper gives no theoretical account of why the DWA weights help. Its account of the learned patterns and of the role of the input embedding is stated as a hypothesis and supported by measurements of the weights and of cosine similarity, not proved.
- The measured gains are perplexities and speeds on these datasets and architectures; the paper does not establish that they carry to other tasks or modalities.
