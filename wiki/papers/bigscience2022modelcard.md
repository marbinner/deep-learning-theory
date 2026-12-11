---
type: paper
title: "BLOOM model card"
authors: [Margaret Mitchell, Giada Pistilli, Yacine Jernite, Ezinwanne Ozoani, Marissa Gerchick, Nazneen Rajani, Alexandra Sasha Luccioni, Irene Solaiman, Maraim Masoud, Somaieh Nikpoor, Carlos Muñoz Ferrandis, Stas Bekman, Christopher Akiki, Danish Contractor, David Lansky, Angelina McMillan-Major, Tristan Thrush, Suzana Ilić, Gérard Dupont, Shayne Longpre, Manan Dey, Stella Biderman, Douwe Kiela, Emi Baylor, Teven Le Scao, Aaron Gokaslan, Julien Launay, Niklas Muennighoff]
year: 2022
venue: "Hugging Face model card"
url: https://huggingface.co/bigscience/bloom
summary: The model card of BLOOM, with the released model's exact parameter count, architecture and training data, its licence and its release date.
review: draft
---

## What it shows

- The released model has 176,247,271,424 parameters, of which 3,596,615,680 are embedding parameters; it has 70 layers, 112 attention heads, a hidden dimension of 14,336 and a sequence length of 2,048.
- It is a decoder-only Transformer modified from Megatron-LM GPT2, with ALiBi positional encodings, GELU activations and layer normalization applied to the word embeddings layer.
- The training data come from 46 natural languages and 13 programming languages, in 1.6 TB of pre-processed text converted into about 350 billion unique tokens; the model saw 366 billion tokens.
- The licence is the RAIL License v1.0 and the release date estimate is 11 July 2022 (the card is version 1.3, dated 6 July 2022).

## Limits

- The card does not give the optimization hyperparameters (learning rate, batch size, warmup, weight decay, gradient clipping), which are in the report and in the training README it links to; it does give the number of epochs (1).
- It reports zero-shot evaluation results on a small number of tasks and says that an earlier evaluation section was removed as incorrect.
