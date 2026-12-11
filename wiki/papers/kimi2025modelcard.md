---
type: paper
title: "Kimi-K2-Instruct model card"
authors: [Moonshot AI]
year: 2025
venue: "Hugging Face model card"
url: https://huggingface.co/moonshotai/Kimi-K2-Instruct
summary: The model card of Kimi-K2-Instruct, with the model's architecture summary, its 15.5-trillion-token pretraining, the licence of the weights and the release of the instruction-tuned checkpoint.
review: draft
---

## What it shows

- Kimi K2 is a mixture-of-experts language model with 1 trillion total parameters and 32 billion activated parameters, pretrained on 15.5 trillion tokens with the MuonClip optimizer.
- The summary table gives 61 layers including one dense layer, an attention hidden dimension of 7168, an expert hidden dimension of 2048, 64 attention heads, 384 experts of which 8 are selected per token, 1 shared expert, a vocabulary of 160K tokens, a context length of 128K tokens, multi-head latent attention (MLA) and the SwiGLU activation.
- The code and the model weights are released under the Modified MIT License.
- The instruction-tuned checkpoint, Kimi-K2-Instruct, is described as a reflex-grade model without long thinking, for chat and agentic use.

## Limits

- The card rounds the vocabulary to 160K and the context length to 128K; the published configuration gives 163840 and 131072.
- The card gives no per-head dimensions, no normalization or residual-stream details, and no training precision.
- The card reports evaluation results but no hyperparameters of pretraining beyond the token count and the optimizer.
