---
type: paper
title: "AFM-4.5B model card"
authors: [Arcee AI]
year: 2025
venue: "Hugging Face model card"
url: "https://huggingface.co/arcee-ai/AFM-4.5B"
aliases: ["AFM-4.5B model card"]
summary: "The model card of AFM-4.5B, Arcee AI's 4.5-billion-parameter instruction-tuned language model: its training data and token budget, its post-training and its architecture."
review: draft
---

## What it shows

- AFM-4.5B is a 4.5 billion parameter instruction-tuned model developed by Arcee.ai, designed for enterprise-grade performance from cloud to edge (first paragraph).
- The base model was trained on a dataset of 8 trillion tokens: 6.5 trillion tokens of general pretraining data followed by 1.5 trillion tokens of midtraining data with an enhanced focus on mathematical reasoning and code generation (first paragraph).
- Following pretraining the model underwent supervised fine-tuning on high-quality instruction datasets, and the instruction-tuned model was further refined through reinforcement learning on verifiable rewards as well as for human preference; a modified TorchTitan was used for pretraining and Axolotl for supervised fine-tuning (first paragraph).
- The architecture follows a standard transformer decoder-only design based on Vaswani et al., with grouped query attention for improved inference efficiency and ReLU^2 activation functions instead of SwiGLU to enable sparsification while maintaining or exceeding performance benchmarks (opening prose, third paragraph; the card's headings are only Model Details, Benchmarks, the usage sections, Quantization support and License).

## Limits

- The card gives the size only as 4.5 billion and names no architecture numbers of its own; the configuration file of the repository holds the exact figures.
- The card names no optimizer, learning-rate schedule, batch size or training precision.