---
type: paper
title: "Phi-4-reasoning model card"
authors: [Microsoft]
year: 2025
venue: "Hugging Face model card"
url: https://huggingface.co/microsoft/Phi-4-reasoning
summary: "The model card of Phi-4-reasoning, Microsoft's open-weight 14B reasoning model fine-tuned from Phi-4, with its MIT licence, April 2025 release, 32K context, 16B training tokens and two-section responses."
review: draft
---

## What it shows

- Phi-4-reasoning is an open-weight reasoning model fine-tuned from Phi-4 using supervised fine-tuning on a dataset of chain-of-thought traces and reinforcement learning; the base model is the same as the previously released Phi-4, a 14B-parameter dense decoder-only Transformer (Model Summary). The card's sentence joins the two stages with "and"; the report gives the reinforcement learning to the separate Phi-4-reasoning-plus model (see Limits).
- Its context length is 32K tokens; it was trained on 16B tokens, of about 8.3B unique tokens, on 32 H100-80G GPUs for 2.5 days between January and April 2025 (Training).
- Model responses have two sections, a reasoning chain-of-thought block followed by a summarization block, and the card's system prompt instructs the model to structure its response into a Thought section within thinking-block tags and then a Solution section (Input Formats).
- The release date is April 30, 2025 and the licence is MIT (License).

## Limits

- The card names no layer count, width, head counts or vocabulary; those are read from the configuration file of the released weights.
- The card's summary sentence mentions reinforcement learning, while the technical report reserves the RL stage for the separate Phi-4-reasoning-plus model; this card's weights are the SFT checkpoint.