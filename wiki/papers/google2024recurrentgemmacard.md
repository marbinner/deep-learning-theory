---
type: paper
title: "RecurrentGemma model card"
authors: [Google]
year: 2024
venue: "Hugging Face model card"
url: "https://huggingface.co/google/recurrentgemma-9b"
aliases: [recurrentgemma9bcard, RecurrentGemma model card]
summary: The model card of the 9B base RecurrentGemma model, with its open weights, its English text inputs and outputs, its training data, its licence and the address of its architecture paper.
review: draft
---

## What it shows

- The card is for the 9B base version of RecurrentGemma, a family of open language models built on the recurrent architecture of the Griffin paper, with both pretrained and instruction-tuned versions available in English (Description).
- It takes a text string and returns generated English text, and is presented for question answering, summarization and reasoning, requiring less memory than Gemma and generating long sequences faster (Description; Inputs and outputs).
- It uses the same training data and data processing as the Gemma model family (Training dataset and data processing).
- It was trained on TPUv5e with JAX and ML Pathways (Hardware and frameworks used during training).
- The weights are released under the Gemma licence, and the card links the Gemma Terms of Use; the authors are Google (Terms of Use; Authors).
- The card reports benchmark scores for the 9B base model and safety scores for the 9B base and instruct models (Benchmark results; Ethics and safety evaluations).

## Limits

- The card gives no release date, parameter count, layer or head counts, width, vocabulary, context length, token count, optimizer, schedule or training precision.
- It gives no post-training recipe for the instruction-tuned variant.
- The benchmark and safety results are Google's own, and the card reports no training compute.
