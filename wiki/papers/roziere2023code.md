---
type: paper
title: "Code Llama: Open Foundation Models for Code"
authors: [Baptiste Rozière, Jonas Gehring, Fabian Gloeckle, Sten Sootla, Itai Gat, Xiaoqing Ellen Tan, Yossi Adi, Jingyu Liu, Romain Sauvestre, Tal Remez, Jérémy Rapin, Artyom Kozhevnikov, Ivan Evtimov, Joanna Bitton, Manish Bhatt, Cristian Canton Ferrer, Aaron Grattafiori, Wenhan Xiong, Alexandre Défossez, Jade Copet, Faisal Azhar, Hugo Touvron, Louis Martin, Nicolas Usunier, Thomas Scialom, Gabriel Synnaeve]
year: 2023
venue: arXiv preprint
arxiv: "2308.12950"
summary: Introduces Code Llama, a family of code-specialized Llama 2 models in 7B, 13B, 34B and 70B parameters, with infilling, long-context fine-tuning and instruction-tuned variants.
review: draft
---

## What it shows

- Releases Code Llama in four sizes, 7B, 13B, 34B and 70B parameters, initialized from the Llama 2 weights and trained on 500B tokens of a code-heavy dataset, except the 70B model, which is trained on 1T tokens (Abstract; Section 2.1).
- Trains the 7B, 13B and 70B models with an infilling objective and leaves the 34B model without it (Section 2.1; Section 2.3).
- Extends the context from Llama 2's 4,096 tokens to 16,384 tokens by long-context fine-tuning that raises the base period of the RoPE frequencies from 10,000 to 1,000,000, and reports stable behaviour on sequences of up to 100,000 tokens (Section 2.4; Section 3.3).
- Trains with AdamW with decay rates 0.9 and 0.95, a cosine schedule with 1,000 warm-up steps that ends at 1/30 of the peak learning rate, and a batch of 4M tokens, using the Llama 2 peak learning rate of 1.5e-4 for the 34B model (Section 2.6).
- Fine-tunes Code Llama - Instruct on the Llama 2 RLHF V5 data and a self-instruct dataset of about 14,000 question-test-solution triplets generated with Llama 2 70B and Code Llama 7B (Section 2.5).

## Limits

- The paper gives the parameter counts only as 7B, 13B, 34B and 70B and does not tabulate the layers, widths, heads or vocabulary of each size; those are read from the configuration files of the released weights.
- It reports the 34B model without infilling, so the infilling results and capabilities of the family do not apply to it (Section 2.1).
- It does not state the precision of training; it reports stable behaviour up to 100,000 tokens and claims support for up to 100,000 tokens at inference time, although the long-context fine-tuning itself uses 16,384-token sequences.
