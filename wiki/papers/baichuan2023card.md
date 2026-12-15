---
type: paper
title: "Baichuan-7B model card"
authors: [Baichuan Intelligent Technology]
year: 2023
venue: "Hugging Face model card"
url: "https://huggingface.co/baichuan-inc/Baichuan-7B"
aliases: [baichuan2023card, "Baichuan-7B model card"]
summary: "The model card of Baichuan-7B, the open-weight 7-billion-parameter bilingual language model of Baichuan Intelligent Technology of June 2023: what the model is, its architecture and its training tokens, its licence and its evaluations."
review: draft
---

The card is published by Baichuan Intelligent Technology on Hugging Face and is not on arXiv; the model has no technical report of its own. The card gives the design as following LLaMA, names the position encoding, the feed-forward activation and the layer normalization, gives a table of hyperparameters, and links the training settings to the code repository `baichuan-inc/Baichuan-7B` on GitHub.

## What it shows

- Describes Baichuan-7B as an open-source large-scale pre-trained model developed by Baichuan Intelligent Technology, based on the Transformer architecture, a model with 7 billion parameters trained on approximately 1.2 trillion tokens, supporting both Chinese and English, with a context window length of 4096 (top of the card).
- Says the overall model is based on the standard Transformer structure with the same model design as LLaMA, uses rotary-embedding as the position encoding, SwiGLU as the feed-forward activation with the feed-forward width changed to 8/3 times the hidden size, that is 11008, and Pre-Normalization based on RMSNorm (Model Sources).
- Gives the hyperparameters in a table: n_parameters 7000559616, n_layers 32, n_heads 32, d_model 4096, vocab size 64000, sequence length 4096 (Model Sources).
- Says the license is the Baichuan-7B License, a custom licence agreement published with the weights, and that unlike LLaMA the licence allows commercial purposes (Why use Baichuan-7B; Model Description).
- Reports 5-shot evaluations: 42.8 average on C-Eval, 36.24 on Gaokao, 34.44 on AGIEval, and 42.3 average on MMLU (Evaluation).
- Says the model was trained on various public datasets and can produce factually incorrect output (Bias, Risks, and Limitations); the training settings are referred to the code repository (Training Details).

## Limits

- The card gives no release date, no training tokens beyond "approximately 1.2 trillion", no optimizer, no learning-rate schedule, no batch size, no training precision and no post-training; the Training Details section refers the training settings to the GitHub repository `baichuan-inc/Baichuan-7B`, whose DeepSpeed configuration is an example for finetuning, not a record of the pretraining run.
- The card names no individual training dataset.
- The card says the model "adopts the same model design as LLaMA" without listing what that design includes beyond the three items it names; the numbers of the released weights are in the `config.json` of the repository, which the entry of [[Baichuan-7B]] reads.