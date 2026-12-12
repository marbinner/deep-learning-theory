---
type: paper
title: "GPT-J-6B: 6B JAX-Based Transformer"
authors: [Ben Wang, Aran Komatsuzaki]
year: 2021
venue: "Aran Komatsuzaki's blog"
url: https://arankomatsuzaki.wordpress.com/2021/06/04/gpt-j/
aliases: ["GPT-J-6B technical report", "GPT-J-6B: A 6 Billion Parameter Autoregressive Language Model", "wanggptj"]
summary: The technical report of GPT-J-6B, EleutherAI's 6-billion-parameter autoregressive Transformer language model trained on the Pile, with its design, training and zero-shot results.
review: draft
---

## What it shows

- Announces the release of GPT-J-6B, a 6-billion-parameter JAX-based (Mesh) Transformer language model, and reports that it performs nearly on par with 6.7B GPT-3 (Curie) on zero-shot downstream tasks (Summary).
- Says that the model design and hyperparameters closely follow those of 6.7B GPT-3, with these differences: it was trained on 400 billion tokens from the Pile dataset of 800 GB of text; no efficient attention was used; the dimension of each attention head is 256, twice that of GPT-3 of comparable size; and it uses rotary embeddings and places the attention layer and the feed-forward layer in parallel (Model design).
- Reports training on a TPU v3-256 pod for roughly five weeks, at a throughput of 151 thousand tokens per second (Model design; Performance).
- Gives the zero-shot evaluation table of GPT-J-6B: LAMBADA perplexity 3.99 and accuracy 69.7%, Winogrande 65.3%, Hellaswag 66.1% and PIQA 76.5% (Performance).

## Limits

- The report gives no exact parameter count, layer count, width, feed-forward width, vocabulary or context length; those numbers are in the model card and in the configuration file of the released weights.
- It gives no optimizer, learning-rate schedule, batch size or number format of training, and it says 400 billion tokens where the model card says 402 billion tokens over 383,500 steps.
- It is a blog post on the second author's WordPress site, linked from the code repository as the model's report; it is not a peer-reviewed publication and has no arXiv identifier.
