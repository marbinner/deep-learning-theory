---
type: paper
title: "Galactica: A Large Language Model for Science"
authors: [Ross Taylor, Marcin Kardas, Guillem Cucurull, Thomas Scialom, Anthony Hartshorn, Elvis Saravia, Andrew Poulton, Viktor Kerkez, Robert Stojnic]
year: 2022
venue: "arXiv preprint"
arxiv: "2211.09085"
summary: Introduces Galactica, a family of decoder-only Transformer language models from 125M to 120B parameters, trained on a curated 106-billion-token scientific corpus with special tokens for citations, reasoning and scientific modalities.
review: draft
---

## What it shows

- Galactica is a family of decoder-only Transformer language models from 125 million to 120 billion parameters (Table 5: 125M, 1.3B, 6.7B, 30B, 120B), trained on a curated corpus of 106 billion tokens of papers, code, reference material, knowledge bases, filtered CommonCrawl and prompts (Sections 3, 4.2 and Table 2).
- The architecture is a decoder-only Transformer with modifications: GeLU activations, a 2048-token context window, no biases in the dense kernels or layer norms following PaLM, learned positional embeddings, and a 50,000-token BPE vocabulary generated from a random 2% subset of the training data (Section 4.1).
- Table 5 gives, for the 120B model, 96 layers, a model dimension of 10,240, 80 heads and a head dimension of 128, a batch size of 2.0M, a maximum learning rate of $0.7\times 10^{-5}$ and a warmup of 1.125B, both of the last two without the unit the report states.
- Training uses AdamW with the moments decayed at 0.9 and 0.95 and weight decay 0.1, gradient-norm clipping at 1.0, a linear learning-rate decay to 10% of its value, and dropout and attention dropout of 0.1 (Section 4.2).
- The models are trained for 450 billion tokens, about 4.25 epochs of the corpus; the 120B model shows its first signs of overfitting at the start of the fifth epoch and training is stopped there (Section 5.1).
- The corpus tokenizes scientific modalities with special tokens: citations between `[START_REF]` and `[END_REF]`, step-by-step reasoning inside a working-memory token `<work>`, and character-level tokenization wrapped in `[START_SMILES]`/`[END_SMILES]`, `[START_AMINO]`/`[END_AMINO]` and `[START_DNA]`/`[END_DNA]` (Section 3.1).
- Task prompts (783,599 prompts, 358 million tokens over chemical properties, multiple-choice QA, extractive QA, summarization, entity extraction, reasoning, dialog and binary QA) are included in pre-training, an approach the paper calls prompt pre-training (Section 3.2, Table 4).
- On LaTeX equations Galactica 120B scores 68.2% against text-davinci-002's 49.0%; with the `<work>` token it scores 41.3% on mathematics MMLU against Chinchilla's 35.7%, and on MATH it scores 20.4% with the chain-of-thought prompt against PaLM 540B's 8.8% with the same prompt, the `<work>` prompt scoring 16.6% (Tables 6, 8, 9).
- Galactica's citation prediction outperforms tuned sparse and dense retrieval approaches, and its predicted citation distribution approaches the ground truth with scale (Sections 5.4.1 and 5.4.2).

## Limits

- The paper reports the corpus, the architecture modifications and the training hyperparameters, but does not give an exact parameter count beyond the rounded figures of Table 5, and says nothing about a training precision or about a key-value head count; the released configuration gives the architecture of the 120B weights.
- The paper names no venue of its own; its first version is of 16 November 2022.
- The paper states that the effects of the prompts included in pre-training versus the core scientific corpus are not disentangled (Section 7.1), and that instruction tuning was not performed.
