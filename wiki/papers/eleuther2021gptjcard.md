---
type: paper
title: "GPT-J-6B model card"
authors: [EleutherAI]
year: 2021
venue: "Hugging Face model card"
url: https://huggingface.co/EleutherAI/gpt-j-6b
aliases: ["GPT-J 6B model card", "EleutherAI/gpt-j-6b model card", "eleuthergptjcard"]
summary: The model card of GPT-J-6B, EleutherAI's 6-billion-parameter autoregressive Transformer language model, with its exact parameter count, architecture, training tokens, licence and intended use.
review: draft
---

## What it shows

- Describes GPT-J 6B as a transformer model trained using Ben Wang's Mesh Transformer JAX, where "GPT-J" names the class of model and "6B" the number of trainable parameters (Model Description).
- Gives the hyperparameters of the released model: 6,053,381,344 parameters, 28 layers, a model dimension of 4096, a feed-forward dimension of 16384, 16 attention heads of dimension 256, a context length of 2048 and a vocabulary of 50257 used entries in an embedding matrix of 50400 rows; rotary position embedding is applied to 64 dimensions of each head (Model Description).
- Says the model was trained for 402 billion tokens over 383,500 steps on a TPU v3-256 pod as an autoregressive language model, using cross-entropy loss to maximize the likelihood of predicting the next token correctly (Training procedure).
- Says the training data is the Pile, a large-scale curated dataset created by EleutherAI (Training data).
- Gives the licence of the weights as Apache 2.0, says the model was not fine-tuned for downstream contexts, and warns that it was trained on English text and may generate harmful or offensive text (metadata; Intended Use and Limitations).
- Reports zero-shot results: LAMBADA perplexity 3.99 and accuracy 69.7%, Winogrande 65.3%, Hellaswag 66.1% and PIQA 76.5% (Evaluation results).

## Limits

- The card gives no release date, optimizer, learning-rate schedule, batch size or number format of training.
- It gives the tokenizer vocabulary as 50257 and the embedding matrix as 50400, of which only 50257 entries are used by the GPT-2 tokenizer.
- It states no normalization placement, residual connection or query-key normalization, and gives no number of key and value heads separate from the 16 attention heads.
- It is a model card, not a peer-reviewed report; the technical report of the model is a blog post.
