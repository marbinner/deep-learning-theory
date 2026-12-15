---
type: paper
title: "Baichuan-13B model card"
aliases: ["Baichuan-13B model card", "Baichuan-13B release page"]
authors: [Baichuan Intelligent Technology]
year: 2023
venue: "GitHub repository and Hugging Face model cards"
url: https://github.com/baichuan-inc/Baichuan-13B
summary: The release page of Baichuan-13B, with the model's architecture and exact parameter count, its training data and token budget, its licences and its release, as the developer discloses them.
review: draft
---

## What it shows

- Baichuan-13B is an open-source, commercially available large-scale language model developed by Baichuan Intelligent Technology following Baichuan-7B, with 13 billion parameters; the release includes the pre-trained Baichuan-13B-Base and the aligned Baichuan-13B-Chat, whose weights were updated on 2023-08-01 (Introduction, Update).
- The Model Details table gives the architecture of the released model: hidden dimension 5,120, 40 layers, 40 attention heads, a vocabulary of 64,000, 13,264,901,120 total parameters, 1.4 trillion training tokens, ALiBi as the position embedding and a maximum length of 4,096; the table lists Baichuan-7B beside it, with RoPE and 1.2 trillion tokens.
- It was trained on 1.4 trillion tokens of high-quality corpora, 40% more than LLaMA-13B, supporting Chinese and English with a context window of 4096; it was the open-source 13B model with the most training data at the time of the release (Introduction).
- Its license: the source code is under Apache 2.0, and community use of the model follows the Community License for Baichuan-13B Model; commercial use of the model or its derivatives needs written authorization applied for by email (Licenses).
- int8 and int4 quantized versions are released alongside, and the model runs 31.6% faster than standard LLaMA-13B on an A100 in fp16, on the ground that ALiBi has a smaller computation load than rotary embeddings (More efficient inference, Performance of Inference).

## Limits

- The page gives no training settings: no optimizer, learning-rate schedule, batch size, precision or number of steps, and no description of how the aligned model was aligned; the model card's training section only points back to this repository, which lists no such settings.
- The page names no individual training dataset, only "high-quality corpora", and gives no evaluation of its own beyond the 5-shot benchmark tables of C-Eval, MMLU and CMMLU.
- The repository has no release date of its own; the dates of the releases are those of the commits of the Hugging Face repositories of the base and chat weights.