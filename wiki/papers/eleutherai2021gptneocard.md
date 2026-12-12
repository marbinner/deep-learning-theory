---
type: paper
title: "GPT-Neo 2.7B model card"
authors: [EleutherAI]
year: 2021
venue: "Hugging Face model card"
url: https://huggingface.co/EleutherAI/gpt-neo-2.7B
aliases: ["GPT-Neo 2.7B model card", "EleutherAI/gpt-neo-2.7B model card", "eleutheragneocard"]
summary: The model card of GPT-Neo 2.7B, EleutherAI's 2.7-billion-parameter autoregressive Transformer language model trained on the Pile, with its training tokens, steps, data, licence and evaluation results.
review: draft
---

## What it shows

- Describes GPT-Neo 2.7B as a transformer model designed using EleutherAI's replication of the GPT-3 architecture; "GPT-Neo" refers to the class of models and "2.7B" to the number of parameters of this particular pre-trained model (Model Description).
- Says the model was trained on the Pile, a large-scale curated dataset created by EleutherAI for the purpose of training this model (Training data).
- Says the model was trained for 420 billion tokens over 400,000 steps as an autoregressive language model, using cross-entropy loss (Training procedure).
- Warns that the model was trained as an autoregressive language model, that the Pile contains profanity, lewd and otherwise abrasive language, and that the model may produce socially unacceptable text; the core functionality is taking a string of text and predicting the next token (Limitations and Biases).
- Reports zero-shot results with the EleutherAI evaluation harness: Pile BPB 0.7165 and Pile PPL 5.646 for GPT-Neo 2.7B, against 0.7527 and 6.159 for GPT-Neo 1.3B, Wikitext PPL 11.39, Lambada PPL 5.626 and accuracy 62.22%, Winogrande 56.50% and Hellaswag 42.73% (Eval results).
- Points to the Zenodo record of the software, "GPT-Neo: Large Scale Autoregressive Language Modeling with Mesh-Tensorflow", DOI 10.5281/zenodo.5297715, and to the Pile paper for the data (BibTeX entry and citation info).

## Limits

- The card gives no architecture numbers: no layer count, width, head count, head dimension, feed-forward width, context length or vocabulary size; the configuration file of the repository, reached through the page's Files tab and not linked from the card, gives them.
- It gives no release date, licence tag in the text (the repository metadata says MIT), optimizer, learning-rate schedule, batch size or number format of training.
- It does not describe the attention pattern of the layers, the positional encoding, the normalization or the residual connections, and it states no post-training of the released checkpoint.
- It is a model card, not a peer-reviewed report; the model has no technical report on arXiv, and the closest description of the codebase is the Zenodo record of the software, DOI 10.5281/zenodo.5297715.
