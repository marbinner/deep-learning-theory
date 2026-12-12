---
type: paper
title: "Improving language understanding with unsupervised learning"
authors:
  - "Alec Radford"
year: 2018
venue: "OpenAI blog"
url: https://openai.com/index/language-unsupervised/
summary: OpenAI's announcement of 11 June 2018 that describes GPT-1's two-stage training and results and says that the model is released.
review: draft
---

## What it shows

- Announces a system that pre-trains a Transformer language model on unlabeled text and then fine-tunes it on supervised tasks, and says "we're also releasing" it (opening paragraphs).
- Reports results on 15 datasets, including 89.9 on SNLI, 82.1 on MNLI matched, 88.3 on SciTail, 88.1 on QNLI, 59.0 on RACE, 86.5 on ROCStories, 45.4 on CoLA and 72.8 on GLUE (results table).
- Describes the pre-training as taking 1 month on 8 GPUs, with a "37-layer (12 block) Transformer architecture" and sequences of up to 512 tokens (Drawbacks).
- Gives the total compute as 0.96 petaflop days (Compute).

## Limits

- The post is an announcement and not a peer-reviewed publication; it points to the technical report for the architecture and the training procedure.
- Its "37-layer (12 block)" is the post's own count and differs from the report's 12-layer count; the post does not say how the 37 layers are counted.
