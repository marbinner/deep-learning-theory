---
type: paper
title: "GPT-NeoX-20B: An Open-Source Autoregressive Language Model"
authors: [Sid Black, Stella Biderman, Eric Hallahan, Quentin Anthony, Leo Gao, Laurence Golding, Horace He, Connor Leahy, Kyle McDonell, Jason Phang, Michael Pieler, USVSN Sai Prashanth, Shivanshu Purohit, Laria Reynolds, Jonathan Tow, Ben Wang, Samuel Weinbach]
year: 2022
venue: "Proceedings of BigScience Episode #5 -- Workshop on Challenges & Perspectives in Creating Large Language Models"
arxiv: "2204.06745"
doi: "10.18653/v1/2022.bigscience-1.9"
summary: Introduces GPT-NeoX-20B, a 20-billion-parameter dense autoregressive language model trained on the Pile, released under a permissive licence, and reports its few-shot performance on language-understanding, mathematics and knowledge tasks.
review: draft
---

## What it shows

- GPT-NeoX-20B is an autoregressive transformer decoder whose architecture largely follows that of GPT-3: 20 billion parameters, of which 19.9 billion are non-embedding parameters, 44 layers, a hidden dimension of 6144 and 64 heads (Section 2).
- Its deviations from GPT-3: rotary embeddings applied to the first 25% of the embedding dimensions (Section 2.1.1), parallel attention and feed-forward blocks with an untied pair of layer normalizations (Section 2.1.2), dense layers only rather than alternating dense and sparse layers (Section 2.1.4).
- It was trained for 150,000 steps on a batch of approximately 3.15M tokens (1,538 contexts of 2,048 tokens each), with AdamW at a learning rate of 0.97e-5 interpolated between GPT-3's 13B and 175B learning rates, a cosine decay to 10% of the original learning rate, and the Pile as its training data (Section 3).
- At the time of submission it was, to the authors' knowledge, the largest dense autoregressive model with publicly available weights (Abstract).
- It gains far more from few-shot evaluation than similarly sized GPT-3 and FairSeq models, and the authors release the training and evaluation code and the model weights under a permissive licence (Abstract).

## Limits

- The model is trained on the Pile used as it is, not deduplicated for this run (Section 3.3); the report says the Pile followed GPT-3 in upsampling high-quality subsets of its data, but that this run used the Pile as-is and does not report further deduplication of the Pile's components for this run.
- The few-shot comparisons are against GPT-3 and FairSeq models on the benchmarks the paper names (Sections 4 and 5).
- The paper reports one model at one scale and one training run; no ablations over training choices are reported.