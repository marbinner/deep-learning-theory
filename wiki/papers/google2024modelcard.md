---
type: paper
title: "Gemma model card"
authors: [Google]
year: 2024
venue: "Hugging Face model card"
url: https://huggingface.co/google/gemma-7b
summary: The model card of the 7B base Gemma model, with its context length, training data, licence and the address of its technical report.
review: draft
---

## What it shows

- The card is for the 7B base version of Gemma, a family of text-to-text, decoder-only language models with open weights, released as pretrained and instruction-tuned variants, in English.
- Models are trained on a context length of 8192 tokens.
- The training data are web documents, code and mathematics, primarily English, totalling 6 trillion tokens; the card describes CSAM filtering, sensitive-data filtering and content-quality filtering.
- The licence of the weights is `gemma`, and the card links the Gemma Terms of Use and the technical report.
- Training used TPUv5e hardware, with JAX and ML Pathways.

## Limits

- The card gives no release date and no layer or head counts, and no parameter counts beyond the size labels of its benchmark table; those are in the technical report and in the configuration file of the released weights.
- The card's benchmark table is an evaluation of the released checkpoints and makes no claim about how they were trained.
