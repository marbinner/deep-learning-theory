---
type: paper
title: "Olmo 3"
authors: [Team Olmo, ":", Allyson Ettinger, Amanda Bertsch, Bailey Kuehl, David Graham, David Heineman, Dirk Groeneveld, Faeze Brahman, Finbarr Timbers, Hamish Ivison, Jacob Morrison, Jake Poznanski, Kyle Lo, Luca Soldaini, Matt Jordan, Mayee Chen, Michael Noukhovitch, Nathan Lambert, Pete Walsh, Pradeep Dasigi, Robert Berry, Saumya Malik, Saurabh Shah, Scott Geng, Shane Arora, Shashank Gupta, Taira Anderson, Teng Xiao, Tyler Murray, Tyler Romero, Victoria Graf, Akari Asai, Akshita Bhagia, Alexander Wettig, Alisa Liu, Aman Rangapur, Chloe Anastasiades, Costa Huang, Dustin Schwenk, Harsh Trivedi, Ian Magnusson, Jaron Lochner, Jiacheng Liu, Lester James V. Miranda, Maarten Sap, Malia Morgan, Michael Schmitz, Michal Guerquin, Michael Wilson, Regan Huff, Ronan Le Bras, Rui Xin, Rulin Shao, Sam Skjonsberg, Shannon Zejiang Shen, Shuyue Stella Li, Tucker Wilde, Valentina Pyatkin, Will Merrill, Yapei Chang, Yuling Gu, Zhiyuan Zeng, Ashish Sabharwal, Luke Zettlemoyer, Pang Wei Koh, Ali Farhadi, Noah A. Smith, Hannaneh Hajishirzi]
year: 2025
venue: "arXiv preprint"
arxiv: "2512.13961"
summary: Introduces the Olmo 3 family of fully open 7B and 32B language models, with their architecture, data, three-stage base training, post-training and evaluation.
review: draft
---

## What it shows

- The Olmo 3 Base 7B and 32B models: decoder-only transformers with SwiGLU feed-forward blocks, RMSNorm, QK-norm, and sliding-window attention in three of every four layers, in a window of 4096 tokens (Section 3.2 and Appendix Table 33).
- Base training in three stages, with the 7B model trained on 5.93T tokens, mid-trained on 100B and long-context extended on 50B, with a modified cosine schedule, a peak learning rate of 3e-4, a batch of 4,194,304 tokens and bfloat16 precision throughout (Section 3.4, Table 35 and Section 3.2).
- Long-context extension to 65,536 tokens with YaRN applied to the full-attention layers of the 7B model (Section 3.6).
- The post-training pipeline of supervised fine-tuning, direct preference optimization and reinforcement learning with verifiable rewards, with the data and evaluation suites of each stage (Sections 4-6).

## Limits

- The report describes the authors' own training runs; the comparisons with other models are on the suites the authors chose.
- The paper gives the architecture in one table and does not report an ablation of the normalization placement or of QK-norm.
