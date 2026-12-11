---
type: paper
title: "PaLM: Scaling Language Modeling with Pathways"
authors: [Aakanksha Chowdhery, Sharan Narang, Jacob Devlin, Maarten Bosma, Gaurav Mishra, Adam Roberts, Paul Barham, Hyung Won Chung, Charles Sutton, Sebastian Gehrmann, Parker Schuh, Kensen Shi, Sasha Tsvyashchenko, Joshua Maynez, Abhishek Rao, Parker Barnes, Yi Tay, Noam Shazeer, Vinodkumar Prabhakaran, Emily Reif, Nan Du, Ben Hutchinson, Reiner Pope, James Bradbury, Jacob Austin, Michael Isard, Guy Gur-Ari, Pengcheng Yin, Toju Duke, Anselm Levskaya, Sanjay Ghemawat, Sunipa Dev, Henryk Michalewski, Xavier Garcia, Vedant Misra, Kevin Robinson, Liam Fedus, Denny Zhou, Daphne Ippolito, David Luan, Hyeontaek Lim, Barret Zoph, Alexander Spiridonov, Ryan Sepassi, David Dohan, Shivani Agrawal, Mark Omernick, Andrew M. Dai, Thanumalayan Sankaranarayana Pillai, Marie Pellat, Aitor Lewkowycz, Erica Moreira, Rewon Child, Oleksandr Polozov, Katherine Lee, Zongwei Zhou, Xuezhi Wang, Brennan Saeta, Mark Diaz, Orhan Firat, Michele Catasta, Jason Wei, Kathy Meier-Hellstern, Douglas Eck, Jeff Dean, Slav Petrov, Noah Fiedel]
year: 2023
venue: "Journal of Machine Learning Research 24(240), 1-113"
arxiv: "2204.02311"
url: "https://jmlr.org/papers/v24/22-1144.html"
summary: Trains a 540-billion-parameter dense decoder-only Transformer on 780 billion tokens with the Pathways system and evaluates it by few-shot prompting on hundreds of English, reasoning, code and multilingual tasks.
review: draft
---

## What it shows

- PaLM is a 540-billion-parameter, densely activated, decoder-only Transformer trained on 780 billion tokens of text and code, on 6,144 TPU v4 chips across two pods with the Pathways system (Abstract, Sections 3 and 4).
- The 540B model has 118 layers, 48 attention heads, a model width of 18,432 and 540.35 billion parameters; the feed-forward width is four times the model width and the attention head size is 256 (Section 2.1, Table 1).
- The report's modifications to the standard Transformer are SwiGLU activations, a parallel formulation of each block, multi-query attention, rotary position embeddings, shared input and output embeddings, no biases, and a 256k-token SentencePiece vocabulary (Section 2).
- The models are trained on one epoch of the 780-billion-token corpus with Adafactor at a learning rate of $10^{-2}$ for the first 10,000 steps and then a decay of $1/\sqrt{k}$ in the step number, with momentum and a dynamic weight decay of the learning rate squared (Sections 3 and 5); Table 21 gives 795 billion tokens for the 62B model.
- PaLM 540B reaches state-of-the-art few-shot results on 28 of the 29 most widely evaluated English language understanding benchmarks, outperforms the finetuned state of the art on several multi-step reasoning tasks with chain-of-thought prompting, and exceeds average human performance on BIG-bench (Abstract and Sections 6.1 to 6.3).
- On roughly 25% of BIG-bench tasks the improvement from 62B to 540B is far larger than from 8B to 62B, which the report calls discontinuous improvement (Section 6.2).
- The report analyses memorization, dataset contamination, bias and toxicity of the model (Sections 7, 8 and 10).

## Limits

- The report presents the model for research and its model card names no release (Appendix E).
- The report does not state the numerical precision of pretraining.
- The training corpus is not released; the report gives its sources and proportions and a datasheet, not the data (Section 3, Appendix D).
- The report evaluates the pretrained model by prompting; its finetuning experiments on SuperGLUE and on code train separate copies, and it reports no instruction tuning or reinforcement learning from human feedback.
