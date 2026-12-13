---
type: paper
title: "RoBERTa: A Robustly Optimized BERT Pretraining Approach"
authors: [Yinhan Liu, Myle Ott, Naman Goyal, Jingfei Du, Mandar Joshi, Danqi Chen, Omer Levy, Mike Lewis, Luke Zettlemoyer, Veselin Stoyanov]
year: 2019
venue: "arXiv preprint"
arxiv: "1907.11692"
summary: "A replication study of BERT pretraining: with longer training, bigger batches, more data, dynamic masking and no next-sentence prediction, the BERT architecture reaches state-of-the-art results on GLUE, RACE and SQuAD."
review: draft
---

## What it shows

- BERT was significantly undertrained: retrained with a larger byte-level BPE vocabulary of 50K units, dynamic masking, inputs of full sentences without the next-sentence prediction loss, large mini-batches of 8K sequences and more data (160 GB of text from five corpora), the 24-layer BERT-large architecture — 24 layers, hidden size 1024, 16 heads, 355M parameters — matches or exceeds every model published after it, reaching 88.5 on the public GLUE leaderboard and new state-of-the-art results on four of the nine GLUE tasks (Sections 1, 4 and 5).
- Pre-training uses [[Adam]] with moment decay rates 0.9 and 0.98, an epsilon of 1e-6 and L2 weight decay 0.01, a peak learning rate of 4e-4 reached after 30K warmup steps and a linear decay after it, and a dropout of 0.1, for 500K steps of batch size 8K sequences (Table 9); the paper does not name the activation function of RoBERTa, and the entry reads `activation: [[GELU]]` from the published configuration file, which sets `hidden_act: gelu`.
- Removing the next-sentence prediction loss matches or slightly improves downstream performance, in contrast to the original BERT paper (Section 4.2); dynamic masking is comparable or slightly better than static masking (Section 4.1), and training with large batches improves perplexity and end-task accuracy (Section 4.3).

## Limits

The paper is an empirical replication study: its claims about which choices matter are measured on the tasks it lists, on models of the sizes it trains, and its reading of its own results — that BERT's masked language model training objective remains competitive with recently proposed alternatives once the design choices it changed are made — is an interpretation of its measurements, not a theorem. It keeps the blocks and the objective of BERT fixed and does not study changes to the architecture; it does change the input format, the packing of the sequences and the text encoding, and measures each.