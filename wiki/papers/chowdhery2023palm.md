---
type: paper
title: "PaLM: Scaling Language Modeling with Pathways"
authors: ["Aakanksha Chowdhery", "Sharan Narang", "Jacob Devlin", "Maarten Bosma", "Gaurav Mishra", "Adam Roberts", "Paul Barham", "Hyung Won Chung", "Charles Sutton", "Sebastian Gehrmann", "Parker Schuh", "Kensen Shi", "Sasha Tsvyashchenko", "Joshua Maynez", "Abhishek Rao", "Parker Barnes", "Yi Tay", "Noam Shazeer", "Vinodkumar Prabhakaran", "Emily Reif", "Nan Du", "Ben Hutchinson", "Reiner Pope", "James Bradbury", "Jacob Austin", "Michael Isard", "Guy Gur-Ari", "Pengcheng Yin", "Toju Duke", "Anselm Levskaya", "Sanjay Ghemawat", "Sunipa Dev", "Henryk Michalewski", "Xavier Garcia", "Vedant Misra", "Kevin Robinson", "Liam Fedus", "Denny Zhou", "Daphne Ippolito", "David Luan", "Hyeontaek Lim", "Barret Zoph", "Alexander Spiridonov", "Ryan Sepassi", "David Dohan", "Shivani Agrawal", "Mark Omernick", "Andrew M. Dai", "Thanumalayan Sankaranarayana Pillai", "Marie Pellat", "Aitor Lewkowycz", "Erica Moreira", "Rewon Child", "Oleksandr Polozov", "Katherine Lee", "Zongwei Zhou", "Xuezhi Wang", "Brennan Saeta", "Mark Diaz", "Orhan Firat", "Michele Catasta", "Jason Wei", "Kathy Meier-Hellstern", "Douglas Eck", "Jeff Dean", "Slav Petrov", "Noah Fiedel"]
year: 2023
venue: "Journal of Machine Learning Research 24(240):1-113"
arxiv: "2204.02311"
summary: PaLM, a 540-billion-parameter densely activated Transformer language model trained with Pathways on 6144 TPU v4 chips, with its training setup, scaling results, and bias and memorization analyses.
review: draft
---

## What it shows

- PaLM is a 540-billion-parameter, densely activated Transformer language model trained on 6144 TPU v4 chips with Pathways, and it reaches state-of-the-art few-shot results on hundreds of language understanding and generation benchmarks (Abstract).
- The training objective is the standard language-modeling loss, the average log probability of all tokens without label smoothing, plus an auxiliary [[Z-loss|z-loss]] of `10^{-4} log^2 Z` that encourages the softmax normalizer `log Z` to be close to zero and is reported to increase the stability of training (Section 5, the item on the loss function).
- The model is a decoder-only Transformer with SwiGLU activations, parallel layers, multi-query attention, RoPE embeddings, shared input-output embeddings and no biases in the dense kernels or layer norms (Section 2).
- The training setup uses fan-in variance scaling for the kernel weights, Adafactor without factorization, global gradient-norm clipping at 1.0 and a dynamic weight decay (Section 5).
- The largest model showed spikes in the loss about 20 times during training despite gradient clipping; training was restarted from about 100 steps before a spike and about 200 to 500 batches were skipped, after which the loss did not spike at that point again (Section 5.1).
- The paper analyzes bias and toxicity and studies memorization of training data as a function of model scale (Abstract).

## Limits

- The z-loss is stated as one item of the training setup; the paper does not derive it or study it on its own.
- The paper reports the model and its evaluations; the z-loss is given with the coefficient $10^{-4}$ and no sweep of it.
