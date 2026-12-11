---
type: paper
title: "facebook/bart-large model card"
authors:
  - "Hugging Face team"
year: 2022
venue: "Hugging Face model card"
url: https://huggingface.co/facebook/bart-large
aliases: ["facebook/bart-large model card"]
summary: The model card and the configuration file of the released BART-large weights, with its licence and the numbers of its architecture.
review: draft
---

## What it shows

- Describes BART as a transformer encoder-decoder with a bidirectional, BERT-like encoder and an autoregressive, GPT-like decoder, pre-trained by corrupting text with a noising function and learning to reconstruct the original text; it names the paper of Lewis et al. and says that the model was first released in the fairseq repository, without a date (the introduction and Model description).
- Gives the licence of the released weights as apache-2.0, in the metadata of the model page.
- Gives the language as English and describes the model as pre-trained on English text (the metadata and the introduction).
- Says that the raw model can be used for text infilling but is mostly meant to be fine-tuned on a supervised dataset (Intended uses & limitations).
- The configuration file of the repository, `config.json`, gives the model as an encoder-decoder with `encoder_layers` and `decoder_layers` of 12, `d_model` of 1024, `encoder_ffn_dim` and `decoder_ffn_dim` of 4096, `encoder_attention_heads` and `decoder_attention_heads` of 16, `vocab_size` of 50265, `max_position_embeddings` of 1024, `activation_function` of `gelu`, `normalize_before` false and `init_std` of 0.02.

## Limits

- The card is written by the Hugging Face team, not by the authors of BART: it says that the team releasing BART did not write a model card for this model.
- It gives no parameter count and no release date, and no training details: no optimizer, learning-rate schedule, batch size, number of tokens or number format, and no training data beyond the language (English text).
- The configuration file states no form of positional encoding, no head dimension, no separate number of key and value heads, and whether the input and output embeddings are tied.
- The `year` is that of the model page's creation in 2022, not of the model, which the paper describes in 2019.
