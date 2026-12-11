---
type: paper
title: "GPT-2 XL model card"
authors:
  - "Hugging Face team"
year: 2022
venue: "Hugging Face model card"
url: https://huggingface.co/openai-community/gpt2-xl
aliases: ["GPT-2 XL model card"]
summary: The model card of the released 1.5-billion-parameter GPT-2, with its licence, its training data and procedure, and its zero-shot results.
review: draft
---

## What it shows

- Describes GPT-2 XL as the 1.5-billion-parameter version of GPT-2, a Transformer-based language model developed by OpenAI and pretrained on English text with a causal language-modeling objective (Model Details).
- Gives the licence of the released weights as the Modified MIT License, shown as `mit` in the metadata of the model page (Model Details).
- Describes WebText as the outbound links of Reddit posts that received at least 3 karma, 40 GB of text with all Wikipedia pages removed and not publicly released (Training Data).
- Gives the tokenizer as a byte-level version of byte-pair encoding with a vocabulary of 50,257, and the inputs as sequences of 1,024 consecutive tokens (Training Procedure).
- Reports the zero-shot results of the 1.5B model: 8.63 perplexity and 63.24% accuracy on LAMBADA, 93.30% and 89.05% on CBT-CN and CBT-NE, 18.34 and 17.48 perplexity on WikiText-2 and WikiText-103, and 0.93 and 0.98 bits per byte and per character on enwiki8 and text8 (Evaluation).

## Limits

- The card is written by the Hugging Face team for the weights it hosts and is undated; the `year` is that of the model page's creation in 2022, not of the model.
- It gives no architecture beyond the parameter count, and no optimizer, schedule, batch size, number format or training-token count; it points to the technical report and to OpenAI's model card for those.
- Its licence is a statement about the copy of the weights that Hugging Face hosts, and the card links to OpenAI's own licence file for the terms.
