---
type: paper
title: "ChatGLM2-6B model card"
authors: [THUDM]
year: 2023
venue: "Hugging Face model card"
url: https://huggingface.co/zai-org/chatglm2-6b
summary: "The model card of the released ChatGLM2-6B weights: the second generation of the ChatGLM family, pretrained on 1.4T bilingual tokens, aligned on human preference, with a 32K base context and a custom licence."
review: draft
---

The card is the README of the Hugging Face repository `zai-org/chatglm2-6b`, which holds the released weights, the configuration file that the entry [[ChatGLM2-6B]] cites and the released implementation `modeling_chatglm.py`. The repository records 2023-06-24 as its creation date, and its `MODEL_LICENSE` is the licence the weights carry. The benchmark tables and the inference-speed table are in the English README of the code repository `THUDM/ChatGLM2-6B` on GitHub, which the card links to, and the licence wording is in the weights' `MODEL_LICENSE`; the card's own link to the benchmark tables, `README.md#evaluation-results`, points to a heading the card does not have. The card's `## 协议` section names the Apache-2.0 code licence and links to the weights' `MODEL_LICENSE` but does not reproduce its full text. The bullets below name the place each statement is read from.

## What it shows

- States that ChatGLM2-6B is the second-generation version of the open-source bilingual (Chinese-English) chat model ChatGLM-6B, retaining its smooth conversation flow and low deployment threshold (Introduction).
- States that ChatGLM2-6B uses the hybrid objective function of GLM, that it has undergone pre-training with 1.4T bilingual tokens and human preference alignment training, and that it improves on the first generation by 23% on MMLU, 33% on CEval, 571% on GSM8K and 60% on BBH (Introduction).
- States that the context length of the base model was extended from 2K in ChatGLM-6B to 32K with FlashAttention, that the dialogue alignment trained with a context length of 8K, and that the current version has limited understanding of single-round ultra-long documents (Introduction).
- States that, based on Multi-Query Attention, ChatGLM2-6B has more efficient inference speed and lower GPU memory usage, that under the official implementation the inference speed increased by 42% compared to the first generation, and that under INT4 quantization the dialogue length a 6G GPU memory supports grew from 1K to 8K (Introduction, item 3).
- States that the weights are completely open for academic research and that free commercial use is allowed after completing the questionnaire (Introduction, item 4), that the code of the repository is under Apache-2.0 and that the weights follow the Model License (协议; `MODEL_LICENSE`).
- Gives the benchmark scores of the base and the aligned model on MMLU, C-Eval, GSM8K and BBH, with the base versions evaluated few-shot and the aligned versions under zero-shot chain-of-thought (Evaluation section of the GitHub `README_EN.md`, not of the card).

## Limits

- The card gives no parameter count, no layer count, width, head count, vocabulary size or key-value head count, and no optimizer, learning-rate schedule, batch size or training precision; the architecture is read from the configuration file and the released implementation, and the release date from [[glm2024chatglm]], whose Table 1 gives 2023-06-25 for ChatGLM2-6B.
- The card names no architecture numbers of its own and no name for the activation or the normalization of the blocks; those are read from the released implementation.
- The card's introduction gives the improvements over the first generation in percentages; the evaluation tables the percentages are computed from are in the GitHub `README_EN.md`, and the card's link to them points to a heading the card does not have.