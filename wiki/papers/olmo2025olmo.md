---
type: paper
title: "Olmo 3"
authors: [Team Olmo, ":", Allyson Ettinger, Amanda Bertsch, Bailey Kuehl, David Graham, David Heineman, Dirk Groeneveld, Faeze Brahman, Finbarr Timbers, Hamish Ivison, Jacob Morrison, Jake Poznanski, Kyle Lo, Luca Soldaini, Matt Jordan, Mayee Chen, Michael Noukhovitch, Nathan Lambert, Pete Walsh, Pradeep Dasigi, Robert Berry, Saumya Malik, Saurabh Shah, Scott Geng, Shane Arora, Shashank Gupta, Taira Anderson, Teng Xiao, Tyler Murray, Tyler Romero, Victoria Graf, Akari Asai, Akshita Bhagia, Alexander Wettig, Alisa Liu, Aman Rangapur, Chloe Anastasiades, Costa Huang, Dustin Schwenk, Harsh Trivedi, Ian Magnusson, Jaron Lochner, Jiacheng Liu, Lester James V. Miranda, Maarten Sap, Malia Morgan, Michael Schmitz, Michal Guerquin, Michael Wilson, Regan Huff, Ronan Le Bras, Rui Xin, Rulin Shao, Sam Skjonsberg, Shannon Zejiang Shen, Shuyue Stella Li, Tucker Wilde, Valentina Pyatkin, Will Merrill, Yapei Chang, Yuling Gu, Zhiyuan Zeng, Ashish Sabharwal, Luke Zettlemoyer, Pang Wei Koh, Ali Farhadi, Noah A. Smith, Hannaneh Hajishirzi]
year: 2025
venue: "arXiv preprint"
arxiv: "2512.13961"
summary: The technical report of the Olmo 3 family of fully open 7B and 32B language models, with the Dolma 3 pretraining data, the midtraining and long-context recipes, and the Dolci post-training data and methods.
review: draft
---

## What it shows

- Olmo 3 is a family of decoder-only Transformer language models at 7B and 32B parameters, released with their weights, training code, data and intermediate checkpoints. The 32B model has 64 blocks of width 5120, 40 query heads and 8 key and value heads, and the 7B model has 32 blocks of width 4096 and 32 query and key-value heads (Table 33).
- The 32B model interleaves sliding-window attention over 4096 tokens in three of every four layers with full attention, and the last layer is always full attention (Section 3.2). Its feed-forward blocks use the SwiGLU activation, its normalization is RMSNorm, its queries and keys are normalized, and its rotary position embeddings have a base of $5 \cdot 10^5$ and are scaled by YaRN on the full-attention layers (Table 33).
- Base training has three stages: pretraining on 5.5T tokens of Dolma 3 Mix (5.93T for the 7B), midtraining on 100B tokens of Dolma 3 Dolmino Mix (run twice for the 32B, whose checkpoints are then averaged), and long-context extension on 100B tokens of Longmino Mix for the 32B (50B for the 7B), which raises the context to 65536 tokens (Sections 2.1, 3.4 to 3.6, Table 35).
- The 32B pretraining run uses a cosine learning-rate schedule truncated at 5.5T tokens, a 2000-step warmup, a peak learning rate of $6 \times 10^{-4}$, a batch of 8,388,608 tokens and bfloat16 precision (Figure 4, Table 35, Section 3.2).
- Dolma 3 Mix is a 5.93T-token mix drawn from a 9.31T-token pool: Common Crawl web text (4.51T tokens, 76.1% of the mix), olmOCR science PDFs (805B, 13.6%), Stack-Edu code (409B, 6.89%), arXiv papers (50.8B), FineMath 3+ (152B) and Wikipedia and Wikibooks (2.51B) (Table 4).
- Post-training produces three variants from the base model: Olmo 3 Think, trained by supervised finetuning, direct preference optimization and reinforcement learning with verifiable rewards to write a thinking trace before its answer; Olmo 3 Instruct, trained by the same three stages without thinking traces; and Olmo 3 RL-Zero 7B, trained by reinforcement learning directly from the base model (Sections 2.2, 4, 5 and 6).

## Limits

- The report does not state the optimizer of pretraining or whether the model is trained to predict more than the next token.
- The report is an arXiv preprint: the record lists no journal reference.
- The model card describes the released 32B checkpoint as an English-language base model; the report's post-training results are for the Think and Instruct variants, not for the base checkpoint.
