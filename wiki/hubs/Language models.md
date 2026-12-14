---
type: hub
summary: "The language models that have been released, open-weight and closed, each with its architecture, its training and what its developer disclosed, so that any two can be compared part by part."
symbol: 'p_\theta(x_{t+1} \mid x_{1:t})'
---

Each entry below is a catalogue entry for one released model: its size, its attention, feed-forward and residual layers, its pretraining and post-training, each part linked to the entry of the component it uses. The numbers of an open-weight model are read from its published configuration file and its report. A closed model has only what its developer disclosed, and the rest stays empty. The [[catalogue]] shows them as a table in which any models can be set side by side.

The list is meant to be complete. Every language model that its developer released, open-weight or closed, has an entry under its developer: the developers stand in alphabetical order, and each developer's families in the order of their release. An open-weight family has an entry for each size that its developer released. A base model and its instruction-tuned version share an entry, and so do the later checkpoints of one model under the same name; a model with a new name, a new size or a new architecture has an entry of its own. Copies that others quantized, merged or fine-tuned are left out, and so are guard, reward and embedding models. A closed model has an entry for each model that its developer named and offered, under the same developer as its open-weight models. The dated snapshots of a model share its entry, and so do its versions fitted to one product or domain (chat, search, deep research, computer use, security, medicine, role play, translation); code, mathematics, reasoning and vision-language models have entries of their own, open-weight or closed. Vision-language models that answer in text are here; image encoders, segmenters, image generators and speech models are in [[Vision and multimodal models]]. A released model that is missing is a gap: add it to its developer's section.

## 01.AI

### Yi

- [[Yi-6B]] (trained-model) — 01.AI's model, on Hugging Face as 01-ai/Yi-6B.
- [[Yi-34B]] (trained-model) — 01.AI's model of November 2023, on Hugging Face as 01-ai/Yi-34B.
- [[Yi-9B]] (trained-model) — 01.AI's model, on Hugging Face as 01-ai/Yi-9B.
- [[Yi-VL-34B]] (trained-model) — 01.AI's vision-language model, on Hugging Face as 01-ai/Yi-VL-34B.
- [[Yi-1.5-6B]] (trained-model) — 01.AI's model, on Hugging Face as 01-ai/Yi-1.5-6B-Chat.
- [[Yi-1.5-9B]] (trained-model) — 01.AI's model, on Hugging Face as 01-ai/Yi-1.5-9B-Chat.
- [[Yi-1.5-34B]] (trained-model) — 01.AI's model, on Hugging Face as 01-ai/Yi-1.5-34B-Chat.
- [[Yi-Coder-9B]] (trained-model) — 01.AI's code model, on Hugging Face as 01-ai/Yi-Coder-9B-Chat.

## AI21 Labs

### Jurassic

- [[Jurassic-1]] (trained-model) — AI21 Labs' 178-billion-parameter model, 2021.
- [[J1-Grande]] (trained-model) — AI21 Labs' closed model of May 2022, whose weights were not released.
- [[Jurassic-2 Large]] (trained-model) — AI21 Labs' closed model of March 2023, whose weights were not released.
- [[Jurassic-2 Grande]] (trained-model) — AI21 Labs' closed model of March 2023, whose weights were not released.
- [[Jurassic-2 Jumbo]] (trained-model) — AI21 Labs' closed model of March 2023, whose weights were not released.

### Jamba

- [[Jamba]] (trained-model) — AI21 Labs' first hybrid of Mamba and attention layers, of March 2024, on Hugging Face as ai21labs/Jamba-v0.1.
- [[Jamba 1.5 Large]] (trained-model) — AI21 Labs's model, on Hugging Face as ai21labs/AI21-Jamba-Large-1.5.
- [[Jamba 1.5 Mini]] (trained-model) — AI21 Labs' model, on Hugging Face as ai21labs/AI21-Jamba-Mini-1.5.
- [[Jamba Reasoning 3B]] (trained-model) — AI21 Labs' reasoning model, on Hugging Face as ai21labs/AI21-Jamba-Reasoning-3B.

## Alibaba (Qwen)

### Qwen

- [[Qwen-7B]] (trained-model) — Alibaba's first open model, of August 2023.
- [[Qwen-1.8B]] (trained-model) — Alibaba's Qwen team's model, on Hugging Face as Qwen/Qwen-1_8B.
- [[Qwen-14B]] (trained-model) — Alibaba's Qwen team's model, on Hugging Face as Qwen/Qwen-14B-Chat.
- [[Qwen-72B]] (trained-model) — Alibaba's Qwen team's model, on Hugging Face as Qwen/Qwen-72B.
- [[Qwen-VL]] (trained-model) — Alibaba's Qwen team's vision-language model, on Hugging Face as Qwen/Qwen-VL-Chat.

### Qwen1.5

- [[Qwen1.5-0.5B]] (trained-model) — Alibaba's Qwen team's model, on Hugging Face as Qwen/Qwen1.5-0.5B.
- [[Qwen1.5-1.8B]] (trained-model) — Alibaba's Qwen team's model, on Hugging Face as Qwen/Qwen1.5-1.8B-Chat.
- [[Qwen1.5-4B]] (trained-model) — Alibaba's Qwen team's model, on Hugging Face as Qwen/Qwen1.5-4B-Chat.
- [[Qwen1.5-7B]] (trained-model) — Alibaba's Qwen team's model, on Hugging Face as Qwen/Qwen1.5-7B-Chat.
- [[Qwen1.5-14B]] (trained-model) — Alibaba's Qwen team's model, on Hugging Face as Qwen/Qwen1.5-14B-Chat.
- [[Qwen1.5-32B]] (trained-model) — Alibaba's Qwen team's model, on Hugging Face as Qwen/Qwen1.5-32B-Chat.
- [[Qwen1.5-72B]] (trained-model) — the largest dense Qwen1.5 model, 2024.
- [[Qwen1.5-110B]] (trained-model) — Alibaba's largest dense Qwen1.5 model, of April 2024.
- [[Qwen1.5-MoE-A2.7B]] (trained-model) — Alibaba's Qwen team's mixture-of-experts model, on Hugging Face as Qwen/Qwen1.5-MoE-A2.7B.
- [[CodeQwen1.5-7B]] (trained-model) — Alibaba's Qwen team's code model, on Hugging Face as Qwen/CodeQwen1.5-7B-Chat.

### Qwen2

- [[Qwen2-0.5B]] (trained-model) — Alibaba's Qwen team's model, on Hugging Face as Qwen/Qwen2-0.5B-Instruct.
- [[Qwen2-1.5B]] (trained-model) — Alibaba's Qwen team's model, on Hugging Face as Qwen/Qwen2-1.5B-Instruct.
- [[Qwen2-7B]] (trained-model) — Alibaba's Qwen team's model, on Hugging Face as Qwen/Qwen2-7B-Instruct.
- [[Qwen2-72B]] (trained-model) — Alibaba's model of June 2024, on Hugging Face as Qwen/Qwen2-72B.
- [[Qwen2-57B-A14B]] (trained-model) — Alibaba's first mixture-of-experts Qwen2 model, of June 2024.
- [[Qwen2-Math-1.5B]] (trained-model) — Alibaba's Qwen team's mathematics model, on Hugging Face as Qwen/Qwen2-Math-1.5B-Instruct.
- [[Qwen2-Math-7B]] (trained-model) — Alibaba's Qwen team's mathematics model, on Hugging Face as Qwen/Qwen2-Math-7B-Instruct.
- [[Qwen2-Math-72B]] (trained-model) — Alibaba's Qwen team's mathematics model, on Hugging Face as Qwen/Qwen2-Math-72B-Instruct.
- [[Qwen2-VL-2B]] (trained-model) — Alibaba's Qwen team's vision-language model, on Hugging Face as Qwen/Qwen2-VL-2B-Instruct.
- [[Qwen2-VL-7B]] (trained-model) — Alibaba's Qwen team's vision-language model, on Hugging Face as Qwen/Qwen2-VL-7B-Instruct.
- [[Qwen2-VL-72B]] (trained-model) — Alibaba's Qwen team's vision-language model, on Hugging Face as Qwen/Qwen2-VL-72B-Instruct.

### Qwen2.5

- [[Qwen2.5-0.5B]] (trained-model) — Alibaba's Qwen team's model, on Hugging Face as Qwen/Qwen2.5-0.5B-Instruct.
- [[Qwen2.5-1.5B]] (trained-model) — Alibaba's Qwen team's model, on Hugging Face as Qwen/Qwen2.5-1.5B-Instruct.
- [[Qwen2.5-3B]] (trained-model) — Alibaba's Qwen team's model, on Hugging Face as Qwen/Qwen2.5-3B-Instruct.
- [[Qwen2.5-7B]] (trained-model) — Alibaba's Qwen team's model, on Hugging Face as Qwen/Qwen2.5-7B.
- [[Qwen2.5-14B]] (trained-model) — Alibaba's Qwen team's model, on Hugging Face as Qwen/Qwen2.5-14B-Instruct.
- [[Qwen2.5-32B]] (trained-model) — Alibaba's Qwen team's model, on Hugging Face as Qwen/Qwen2.5-32B-Instruct.
- [[Qwen2.5-72B]] (trained-model) — Alibaba's Qwen team's model, on Hugging Face as Qwen/Qwen2.5-72B.
- [[Qwen2.5-7B-Instruct-1M]] (trained-model) — Alibaba's Qwen team's model, on Hugging Face as Qwen/Qwen2.5-7B-Instruct-1M.
- [[Qwen2.5-14B-Instruct-1M]] (trained-model) — Alibaba's Qwen team's model, on Hugging Face as Qwen/Qwen2.5-14B-Instruct-1M.
- [[Qwen2.5-Coder-0.5B]] (trained-model) — Alibaba's Qwen team's code model, on Hugging Face as Qwen/Qwen2.5-Coder-0.5B-Instruct.
- [[Qwen2.5-Coder-1.5B]] (trained-model) — Alibaba's Qwen team's code model, on Hugging Face as Qwen/Qwen2.5-Coder-1.5B-Instruct.
- [[Qwen2.5-Coder-3B]] (trained-model) — Alibaba's Qwen team's code model, on Hugging Face as Qwen/Qwen2.5-Coder-3B-Instruct.
- [[Qwen2.5-Coder-7B]] (trained-model) — Alibaba's Qwen team's code model, on Hugging Face as Qwen/Qwen2.5-Coder-7B-Instruct.
- [[Qwen2.5-Coder-14B]] (trained-model) — Alibaba's Qwen team's code model, on Hugging Face as Qwen/Qwen2.5-Coder-14B-Instruct.
- [[Qwen2.5-Coder-32B]] (trained-model) — Alibaba's code model of November 2024, on Hugging Face as Qwen/Qwen2.5-Coder-32B.
- [[Qwen2.5-Math-1.5B]] (trained-model) — Alibaba's Qwen team's mathematics model, on Hugging Face as Qwen/Qwen2.5-Math-1.5B.
- [[Qwen2.5-Math-7B]] (trained-model) — Alibaba's Qwen team's mathematics model, on Hugging Face as Qwen/Qwen2.5-Math-7B.
- [[Qwen2.5-Math-72B]] (trained-model) — the Qwen2.5 model trained further on mathematics, 2024.
- [[Qwen2.5-VL-3B]] (trained-model) — Alibaba's Qwen team's vision-language model, on Hugging Face as Qwen/Qwen2.5-VL-3B-Instruct.
- [[Qwen2.5-VL-7B]] (trained-model) — Alibaba's Qwen team's vision-language model, on Hugging Face as Qwen/Qwen2.5-VL-7B-Instruct.
- [[Qwen2.5-VL-32B]] (trained-model) — Alibaba's Qwen team's vision-language model, on Hugging Face as Qwen/Qwen2.5-VL-32B-Instruct.
- [[Qwen2.5-VL-72B]] (trained-model) — the Qwen2.5 model that reads images and video, 2025.
- [[Qwen2.5-Omni-3B]] (trained-model) — Alibaba's Qwen team's model that reads text, images, audio and video, on Hugging Face as Qwen/Qwen2.5-Omni-3B.
- [[Qwen2.5-Omni-7B]] (trained-model) — the Qwen model that reads and speaks text, images, audio and video, 2025.
- [[QwQ-32B-Preview]] (trained-model) — Alibaba's Qwen team's reasoning model, on Hugging Face as Qwen/QwQ-32B-Preview.
- [[QwQ-32B]] (trained-model) — Alibaba's reasoning model of March 2025, on Hugging Face as Qwen/QwQ-32B.
- [[QVQ-72B-Preview]] (trained-model) — Alibaba's Qwen team's vision-language reasoning model, on Hugging Face as Qwen/QVQ-72B-Preview.

### Qwen3

- [[Qwen3-0.6B]] (trained-model) — Alibaba's Qwen team's model, on Hugging Face as Qwen/Qwen3-0.6B.
- [[Qwen3-1.7B]] (trained-model) — Alibaba's Qwen team's model, on Hugging Face as Qwen/Qwen3-1.7B.
- [[Qwen3-4B]] (trained-model) — Alibaba's Qwen team's model, on Hugging Face as Qwen/Qwen3-4B.
- [[Qwen3-8B]] (trained-model) — Alibaba's Qwen team's model, on Hugging Face as Qwen/Qwen3-8B.
- [[Qwen3-14B]] (trained-model) — Alibaba's Qwen team's model, on Hugging Face as Qwen/Qwen3-14B.
- [[Qwen3-32B]] (trained-model) — Alibaba's Qwen team's model, on Hugging Face as Qwen/Qwen3-32B.
- [[Qwen3-30B-A3B]] (trained-model) — Alibaba's Qwen team's model, on Hugging Face as Qwen/Qwen3-30B-A3B.
- [[Qwen3-235B-A22B]] (trained-model) — Alibaba's Qwen team's model, on Hugging Face as Qwen/Qwen3-235B-A22B.
- [[Qwen3-Coder-30B-A3B]] (trained-model) — Alibaba's Qwen team's code model, on Hugging Face as Qwen/Qwen3-Coder-30B-A3B-Instruct.
- [[Qwen3-Coder-480B-A35B]] (trained-model) — Alibaba's mixture-of-experts code model of July 2025.
- [[Qwen3-Next-80B-A3B]] (trained-model) — Alibaba's Qwen team's model, on Hugging Face as Qwen/Qwen3-Next-80B-A3B-Instruct.
- [[Qwen3-Coder-Next]] (trained-model) — Alibaba's Qwen team's code model, on Hugging Face as Qwen/Qwen3-Coder-Next.
- [[Qwen3-VL-2B]] (trained-model) — Alibaba's Qwen team's vision-language model, on Hugging Face as Qwen/Qwen3-VL-2B-Instruct.
- [[Qwen3-VL-4B]] (trained-model) — Alibaba's Qwen team's vision-language model, on Hugging Face as Qwen/Qwen3-VL-4B-Instruct.
- [[Qwen3-VL-8B]] (trained-model) — Alibaba's Qwen team's vision-language model, on Hugging Face as Qwen/Qwen3-VL-8B-Instruct.
- [[Qwen3-VL-32B]] (trained-model) — Alibaba's Qwen team's vision-language model, on Hugging Face as Qwen/Qwen3-VL-32B-Instruct.
- [[Qwen3-VL-30B-A3B]] (trained-model) — Alibaba's Qwen team's vision-language model, on Hugging Face as Qwen/Qwen3-VL-30B-A3B-Instruct.
- [[Qwen3-VL-235B-A22B]] (trained-model) — Alibaba's Qwen team's vision-language model, on Hugging Face as Qwen/Qwen3-VL-235B-A22B-Instruct.
- [[Qwen3-Omni-30B-A3B]] (trained-model) — Alibaba's Qwen team's model that reads text, images, audio and video, on Hugging Face as Qwen/Qwen3-Omni-30B-A3B-Instruct.

### Qwen3.5 and Qwen3.6

- [[Qwen3.5-0.8B]] (trained-model) — Alibaba's Qwen team's model, on Hugging Face as Qwen/Qwen3.5-0.8B.
- [[Qwen3.5-2B]] (trained-model) — Alibaba's Qwen team's model, on Hugging Face as Qwen/Qwen3.5-2B.
- [[Qwen3.5-4B]] (trained-model) — Alibaba's Qwen team's model, on Hugging Face as Qwen/Qwen3.5-4B.
- [[Qwen3.5-9B]] (trained-model) — Alibaba's Qwen team's model, on Hugging Face as Qwen/Qwen3.5-9B.
- [[Qwen3.5-27B]] (trained-model) — Alibaba's Qwen team's model, on Hugging Face as Qwen/Qwen3.5-27B.
- [[Qwen3.5-35B-A3B]] (trained-model) — Alibaba's Qwen team's model, on Hugging Face as Qwen/Qwen3.5-35B-A3B.
- [[Qwen3.5-122B-A10B]] (trained-model) — Alibaba's Qwen team's model, on Hugging Face as Qwen/Qwen3.5-122B-A10B.
- [[Qwen3.5-397B-A17B]] (trained-model) — Alibaba's Qwen team's model, on Hugging Face as Qwen/Qwen3.5-397B-A17B.
- [[Qwen3.6-27B]] (trained-model) — Alibaba's Qwen team's model, on Hugging Face as Qwen/Qwen3.6-27B.
- [[Qwen3.6-35B-A3B]] (trained-model) — Alibaba's Qwen team's model, on Hugging Face as Qwen/Qwen3.6-35B-A3B.

### Qwen3.8 and Qwen4

- [[Qwen3.8-27B]] (trained-model) — Alibaba's Qwen team's model, on Hugging Face as Qwen/Qwen3.8-27B.
- [[Qwen3.8-Flash-Next]] (trained-model) — Alibaba's Qwen team's model, on Hugging Face as Qwen/Qwen3.8-Flash-Next.
- [[Qwen3.8-2.4T-A95B]] (trained-model) — Alibaba's Qwen team's model, on Hugging Face as Qwen/Qwen3.8-2.4T-A95B.
- [[Qwen4-35B-A3B]] (trained-model) — Alibaba's Qwen team's model, on Hugging Face as Qwen/Qwen4-35B-A3B.

### Closed Qwen models

- [[Tongyi Qianwen]] (trained-model) — Alibaba's Qwen team's closed model of April 2023, whose weights were not released.
- [[Tongyi Qianwen 2.0]] (trained-model) — Alibaba's Qwen team's closed model of October 2023, whose weights were not released.
- [[Qwen-Max]] (trained-model) — Alibaba's Qwen team's closed model, whose weights were not released.
- [[Qwen-Plus]] (trained-model) — Alibaba's Qwen team's closed model, whose weights were not released.
- [[Qwen-Turbo]] (trained-model) — Alibaba's Qwen team's closed model, whose weights were not released.
- [[Qwen-VL-Plus]] (trained-model) — Alibaba's Qwen team's closed model of January 2024, whose weights were not released.
- [[Qwen-VL-Max]] (trained-model) — Alibaba's Qwen team's closed model of January 2024, whose weights were not released.
- [[Qwen2.5-Turbo]] (trained-model) — Alibaba's Qwen team's closed model of November 2024, whose weights were not released.
- [[Qwen2.5-Max]] (trained-model) — Alibaba's Qwen team's closed model of January 2025, whose weights were not released.
- [[QwQ-Max-Preview]] (trained-model) — Alibaba's Qwen team's closed model of February 2025, whose weights were not released.
- [[QVQ-Max]] (trained-model) — Alibaba's Qwen team's closed model of March 2025, whose weights were not released.
- [[Qwen3-Max]] (trained-model) — Alibaba's Qwen team's closed model of September 2025, whose weights were not released.
- [[Qwen3-Max-Thinking]] (trained-model) — Alibaba's Qwen team's closed model of January 2026, whose weights were not released.
- [[Qwen3.6-Plus]] (trained-model) — Alibaba's Qwen team's closed model of April 2026, whose weights were not released.
- [[Qwen3.6-Max-Preview]] (trained-model) — Alibaba's Qwen team's closed model of April 2026, whose weights were not released.
- [[Qwen3.7-Max]] (trained-model) — Alibaba's Qwen team's closed model of May 2026, whose weights were not released.
- [[Qwen3.7-Plus]] (trained-model) — Alibaba's Qwen team's closed model of June 2026, whose weights were not released.
- [[Qwen3.7-Flash]] (trained-model) — Alibaba's Qwen team's closed model of July 2026, whose weights were not released.
- [[Qwen4-Max]] (trained-model) — Alibaba's Qwen team's closed model of November 2026, whose weights were not released.

## Allen Institute for AI

### Early models

- [[ELMo]] (trained-model) — AllenNLP's deep contextualized word representations from bidirectional LSTMs, 2018.

### OLMo

- [[OLMo 7B]] (trained-model) — AI2's first fully open model, of February 2024, on Hugging Face as allenai/OLMo-7B.
- [[OLMo 1B]] (trained-model) — the Allen Institute for AI's model, on Hugging Face as allenai/OLMo-1B.
- [[OLMoE-1B-7B]] (trained-model) — the Allen Institute for AI's model, on Hugging Face as allenai/OLMoE-1B-7B-0125.
- [[OLMo 2 1B]] (trained-model) — the Allen Institute for AI's model, on Hugging Face as allenai/OLMo-2-0425-1B.
- [[OLMo 2 7B]] (trained-model) — the Allen Institute for AI's model, on Hugging Face as allenai/OLMo-2-1124-7B.
- [[OLMo 2 13B]] (trained-model) — the Allen Institute for AI's model, on Hugging Face as allenai/OLMo-2-1124-13B.
- [[OLMo 2 32B]] (trained-model) — the Allen Institute for AI's model, on Hugging Face as allenai/OLMo-2-0325-32B.
- [[Olmo 3 7B]] (trained-model) — the Allen Institute for AI's model, on Hugging Face as allenai/Olmo-3-7B-Instruct.
- [[Olmo 3 32B]] (trained-model) — the Allen Institute for AI's model, on Hugging Face as allenai/Olmo-3-1125-32B.
- [[Olmo 3.1 32B]] (trained-model) — the Allen Institute for AI's model, on Hugging Face as allenai/Olmo-3.1-32B-Instruct.
- [[Olmo Hybrid 7B]] (trained-model) — the Allen Institute for AI's model, on Hugging Face as allenai/Olmo-Hybrid-7B.

### Tulu

- [[Tulu 2 70B]] (trained-model) — the Allen Institute for AI's model, on Hugging Face as allenai/tulu-2-dpo-70b.
- [[Tulu 3 8B]] (trained-model) — the Allen Institute for AI's model, on Hugging Face as allenai/Llama-3.1-Tulu-3-8B.
- [[Tulu 3 70B]] (trained-model) — the Allen Institute for AI's Tülu 3, a post-trained Llama 3.1 70B, on Hugging Face as allenai/Llama-3.1-Tulu-3-70B.
- [[Tulu 3 405B]] (trained-model) — the Allen Institute for AI's model, on Hugging Face as allenai/Llama-3.1-Tulu-3-405B.

### Molmo

- [[MolmoE-1B]] (trained-model) — the Allen Institute for AI's vision-language model, on Hugging Face as allenai/MolmoE-1B-0924.
- [[Molmo 7B-D]] (trained-model) — the Allen Institute for AI's vision-language model, on Hugging Face as allenai/Molmo-7B-D-0924.
- [[Molmo 72B]] (trained-model) — the Allen Institute for AI's vision-language model, on Hugging Face as allenai/Molmo-72B-0924.
- [[Molmo2 4B]] (trained-model) — the Allen Institute for AI's vision-language model, on Hugging Face as allenai/Molmo2-4B.
- [[Molmo2 8B]] (trained-model) — the Allen Institute for AI's vision-language model, on Hugging Face as allenai/Molmo2-8B.
- [[Molmo3 4B]] (trained-model) — the Allen Institute for AI's vision-language model, on Hugging Face as allenai/Molmo3-4B.
- [[Molmo3 8B]] (trained-model) — the Allen Institute for AI's vision-language model, on Hugging Face as allenai/Molmo3-8B.

## Amazon

### Titan

- [[Amazon Titan Text Lite]] (trained-model) — Amazon's closed model of November 2023, whose weights were not released.
- [[Amazon Titan Text Express]] (trained-model) — Amazon's closed model of November 2023, whose weights were not released.
- [[Amazon Titan Text Premier]] (trained-model) — Amazon's closed model of May 2024, whose weights were not released.

### Nova

- [[Amazon Nova Micro]] (trained-model) — Amazon's closed model of December 2024, whose weights were not released.
- [[Amazon Nova Lite]] (trained-model) — Amazon's closed model of December 2024, whose weights were not released.
- [[Amazon Nova Pro]] (trained-model) — Amazon's closed model of December 2024, whose weights were not released.
- [[Amazon Nova Premier]] (trained-model) — Amazon's closed model of April 2025, whose weights were not released.
- [[Amazon Nova 2 Lite]] (trained-model) — Amazon's closed model of December 2025, whose weights were not released.
- [[Amazon Nova 2 Pro]] (trained-model) — Amazon's closed model of December 2025, whose weights were not released.
- [[Amazon Nova 2 Omni]] (trained-model) — Amazon's closed model of December 2025, whose weights were not released.

## Anthropic

### Claude 1 and 2

- [[Claude 1]] (trained-model) — Anthropic's closed model of March 2023, whose weights were not released.
- [[Claude Instant]] (trained-model) — Anthropic's closed model of March 2023, whose weights were not released.
- [[Claude 2]] (trained-model) — Anthropic's model of July 2023.
- [[Claude Instant 1.2]] (trained-model) — Anthropic's closed model of August 2023, whose weights were not released.
- [[Claude 2.1]] (trained-model) — Anthropic's closed model of November 2023, whose weights were not released.

### Claude 3

- [[Claude 3 Opus]] (trained-model) — Anthropic's largest model of the Claude 3 family of March 2024.
- [[Claude 3 Sonnet]] (trained-model) — Anthropic's closed model of March 2024, whose weights were not released.
- [[Claude 3 Haiku]] (trained-model) — Anthropic's smallest Claude 3 model, of March 2024.

### Claude 3.5 and 3.7

- [[Claude 3.5 Sonnet]] (trained-model) — Anthropic's model of June 2024.
- [[Claude 3.5 Haiku]] (trained-model) — Anthropic's small model of October 2024.
- [[Claude 3.7 Sonnet]] (trained-model) — Anthropic's first model with extended thinking, of February 2025.

### Claude 4

- [[Claude Opus 4]] (trained-model) — Anthropic's model of May 2025, with its system card.
- [[Claude Sonnet 4]] (trained-model) — Anthropic's model of May 2025, released with Claude Opus 4.
- [[Claude Opus 4.1]] (trained-model) — Anthropic's model of August 2025.
- [[Claude Sonnet 4.5]] (trained-model) — Anthropic's model of September 2025, with its system card.
- [[Claude Haiku 4.5]] (trained-model) — Anthropic's small model of October 2025.
- [[Claude Opus 4.5]] (trained-model) — Anthropic's model of November 2025, with its system card.
- [[Claude Opus 4.6]] (trained-model) — Anthropic's closed model of February 2026, whose weights were not released.
- [[Claude Sonnet 4.6]] (trained-model) — Anthropic's closed model of February 2026, whose weights were not released.
- [[Claude Mythos Preview]] (trained-model) — Anthropic's closed model of April 2026, whose weights were not released.
- [[Claude Opus 4.7]] (trained-model) — Anthropic's closed model of April 2026, whose weights were not released.
- [[Claude Opus 4.8]] (trained-model) — Anthropic's closed model of May 2026, whose weights were not released.

### Claude 5

- [[Claude Fable 5]] (trained-model) — Anthropic's closed model of June 2026, whose weights were not released.
- [[Claude Mythos 5]] (trained-model) — Anthropic's closed model of June 2026, whose weights were not released.
- [[Claude Sonnet 5]] (trained-model) — Anthropic's closed model of June 2026, whose weights were not released.
- [[Claude Opus 5]] (trained-model) — Anthropic's closed model of July 2026, whose weights were not released.
- [[Claude Fable 5.1]] (trained-model) — Anthropic's closed model of September 2026, whose weights were not released.
- [[Claude Mythos 5.1]] (trained-model) — Anthropic's closed model of September 2026, whose weights were not released.
- [[Claude Opus 5.5]] (trained-model) — Anthropic's model of the Claude 5 family, with its system card.
- [[Claude Sonnet 5.5]] (trained-model) — Anthropic's closed model of September 2026, whose weights were not released.
- [[Claude Haiku 5.5]] (trained-model) — Anthropic's closed model of October 2026, whose weights were not released.
- [[Claude Fable 5.2]] (trained-model) — Anthropic's closed model of November 2026, whose weights were not released.
- [[Claude Mythos 5.2]] (trained-model) — Anthropic's closed model of November 2026, whose weights were not released.

## Apple

### OpenELM and DCLM

- [[OpenELM-270M]] (trained-model) — Apple's model, on Hugging Face as apple/OpenELM-270M-Instruct.
- [[OpenELM-3B]] (trained-model) — Apple's model, on Hugging Face as apple/OpenELM-3B-Instruct.
- [[DCLM-7B]] (trained-model) — Apple's model, on Hugging Face as apple/DCLM-7B.

### FastVLM

- [[FastVLM-0.5B]] (trained-model) — Apple's vision-language model, on Hugging Face as apple/FastVLM-0.5B.
- [[FastVLM-7B]] (trained-model) — Apple's vision-language model, on Hugging Face as apple/FastVLM-7B.

## Arcee AI

### AFM and Trinity

- [[AFM-4.5B]] (trained-model) — Arcee AI's model, on Hugging Face as arcee-ai/AFM-4.5B.
- [[Trinity Mini]] (trained-model) — Arcee AI's model, on Hugging Face as arcee-ai/Trinity-Mini.
- [[Trinity Large]] (trained-model) — Arcee AI's model, on Hugging Face as arcee-ai/Trinity-Large-Base.

## Baichuan

### Baichuan

- [[Baichuan-7B]] (trained-model) — Baichuan's model, on Hugging Face as baichuan-inc/Baichuan-7B.
- [[Baichuan-13B]] (trained-model) — Baichuan's model, on Hugging Face as baichuan-inc/Baichuan-13B-Chat.
- [[Baichuan 2 7B]] (trained-model) — Baichuan's model, on Hugging Face as baichuan-inc/Baichuan2-7B-Chat.
- [[Baichuan 2 13B]] (trained-model) — Baichuan's bilingual model of September 2023.

## Baidu

### ERNIE before 4.5

- [[ERNIE 3.5]] (trained-model) — Baidu's closed model of March 2023, whose weights were not released.
- [[ERNIE Lite]] (trained-model) — Baidu's closed model of June 2023, whose weights were not released.
- [[ERNIE 4.0]] (trained-model) — Baidu's closed model of October 2023, whose weights were not released.
- [[ERNIE Speed]] (trained-model) — Baidu's closed model of January 2024, whose weights were not released.
- [[ERNIE Tiny]] (trained-model) — Baidu's closed model of March 2024, whose weights were not released.
- [[ERNIE 4.0 Turbo]] (trained-model) — Baidu's closed model of June 2024, whose weights were not released.
- [[ERNIE Speed Pro]] (trained-model) — Baidu's closed model of August 2024, whose weights were not released.
- [[ERNIE Lite Pro]] (trained-model) — Baidu's closed model of September 2024, whose weights were not released.
- [[ERNIE Code3]] (trained-model) — Baidu's closed model of December 2024, whose weights were not released.

### ERNIE 4.5 and later

- [[ERNIE 4.5 0.3B]] (trained-model) — Baidu's model, on Hugging Face as baidu/ERNIE-4.5-0.3B-PT.
- [[ERNIE 4.5 21B-A3B]] (trained-model) — Baidu's model, on Hugging Face as baidu/ERNIE-4.5-21B-A3B-PT.
- [[ERNIE 4.5 300B-A47B]] (trained-model) — Baidu's model, on Hugging Face as baidu/ERNIE-4.5-300B-A47B-PT.
- [[ERNIE 4.5 VL 28B-A3B]] (trained-model) — Baidu's vision-language model, on Hugging Face as baidu/ERNIE-4.5-VL-28B-A3B-PT.
- [[ERNIE 4.5 VL 424B-A47B]] (trained-model) — Baidu's vision-language model, on Hugging Face as baidu/ERNIE-4.5-VL-424B-A47B-PT.
- [[ERNIE X1]] (trained-model) — Baidu's closed model of April 2025, whose weights were not released.
- [[ERNIE 4.5 Turbo]] (trained-model) — Baidu's closed model of April 2025, whose weights were not released.
- [[ERNIE 4.5 Turbo VL]] (trained-model) — Baidu's closed model of April 2025, whose weights were not released.
- [[ERNIE X1 Turbo]] (trained-model) — Baidu's closed model of April 2025, whose weights were not released.
- [[ERNIE X1.1]] (trained-model) — Baidu's closed model of September 2025, whose weights were not released.
- [[ERNIE 5.0]] (trained-model) — Baidu's closed model of November 2025, whose weights were not released.
- [[ERNIE 5.1]] (trained-model) — Baidu's closed model of May 2026, whose weights were not released.
- [[ERNIE 5.5 Flash]] (trained-model) — Baidu's model, on Hugging Face as baidu/ERNIE-5.5-Flash-Base.

## BigCode

### StarCoder

- [[SantaCoder]] (trained-model) — BigCode's code model, on Hugging Face as bigcode/santacoder.
- [[StarCoder]] (trained-model) — BigCode's 15.5-billion-parameter code model of May 2023.
- [[StarCoder2-3B]] (trained-model) — BigCode's code model, on Hugging Face as bigcode/starcoder2-3b.
- [[StarCoder2-7B]] (trained-model) — BigCode's code model, on Hugging Face as bigcode/starcoder2-7b.
- [[StarCoder2-15B]] (trained-model) — BigCode's code model of February 2024, on Hugging Face as bigcode/starcoder2-15b.

## BigScience

### BLOOM and T0

- [[T0]] (trained-model) — BigScience's T5 fine-tuned on many prompted tasks, 2021.
- [[BLOOM]] (trained-model) — BigScience's model, on Hugging Face as bigscience/bloom.
- [[BLOOMZ]] (trained-model) — BigScience's BLOOM fine-tuned on prompts of many tasks, on Hugging Face as bigscience/bloomz.

## ByteDance

### Seed

- [[Seed-Coder-8B]] (trained-model) — ByteDance Seed's code model, on Hugging Face as ByteDance-Seed/Seed-Coder-8B-Instruct.
- [[Seed-OSS-36B]] (trained-model) — ByteDance's open model of August 2025.
- [[BAGEL-7B-MoT]] (trained-model) — ByteDance Seed's model that both reads and generates images, on Hugging Face as ByteDance-Seed/BAGEL-7B-MoT.

### Skylark and Doubao

- [[Skylark-lite]] (trained-model) — ByteDance Seed's closed model of August 2023, whose weights were not released.
- [[Skylark-plus]] (trained-model) — ByteDance Seed's closed model of August 2023, whose weights were not released.
- [[Skylark-pro]] (trained-model) — ByteDance Seed's closed model of August 2023, whose weights were not released.
- [[Skylark2-pro]] (trained-model) — ByteDance Seed's closed model of December 2023, whose weights were not released.
- [[Skylark2-lite]] (trained-model) — ByteDance Seed's closed model of January 2024, whose weights were not released.
- [[Doubao-pro]] (trained-model) — ByteDance Seed's closed model of May 2024, whose weights were not released.
- [[Doubao-lite]] (trained-model) — ByteDance Seed's closed model of May 2024, whose weights were not released.
- [[Doubao-vision-pro]] (trained-model) — ByteDance Seed's closed model of December 2024, whose weights were not released.
- [[Doubao-vision-lite]] (trained-model) — ByteDance Seed's closed model of December 2024, whose weights were not released.
- [[Doubao-1.5-pro]] (trained-model) — ByteDance Seed's closed model of January 2025, whose weights were not released.
- [[Doubao-1.5-lite]] (trained-model) — ByteDance Seed's closed model of January 2025, whose weights were not released.
- [[Doubao-1.5-vision-pro]] (trained-model) — ByteDance Seed's closed model of January 2025, whose weights were not released.
- [[Doubao-1.5-thinking-pro]] (trained-model) — ByteDance Seed's closed model of April 2025, whose weights were not released.
- [[Doubao-1.5-vision-lite]] (trained-model) — ByteDance Seed's closed model of April 2025, whose weights were not released.
- [[Doubao-1.5-thinking-vision-pro]] (trained-model) — ByteDance Seed's closed model of May 2025, whose weights were not released.

### Doubao-Seed

- [[Doubao-Seed-1.6]] (trained-model) — ByteDance Seed's closed model of June 2025, whose weights were not released.
- [[Doubao-Seed-1.6-thinking]] (trained-model) — ByteDance Seed's closed model of June 2025, whose weights were not released.
- [[Doubao-Seed-1.6-flash]] (trained-model) — ByteDance Seed's closed model of June 2025, whose weights were not released.
- [[Doubao-Seed-1.6-vision]] (trained-model) — ByteDance Seed's closed model of August 2025, whose weights were not released.
- [[Doubao-Seed-1.6-lite]] (trained-model) — ByteDance Seed's closed model of October 2025, whose weights were not released.
- [[Doubao-Seed-Code]] (trained-model) — ByteDance Seed's closed model of November 2025, whose weights were not released.
- [[Doubao-Seed-1.8]] (trained-model) — ByteDance Seed's closed model of December 2025, whose weights were not released.
- [[Doubao-Seed-2.0-pro]] (trained-model) — ByteDance Seed's closed model of February 2026, whose weights were not released.
- [[Doubao-Seed-2.0-lite]] (trained-model) — ByteDance Seed's closed model of February 2026, whose weights were not released.
- [[Doubao-Seed-2.0-mini]] (trained-model) — ByteDance Seed's closed model of February 2026, whose weights were not released.
- [[Doubao-Seed-2.0-Code]] (trained-model) — ByteDance Seed's closed model of February 2026, whose weights were not released.
- [[Doubao-Seed-2.1-pro]] (trained-model) — ByteDance Seed's closed model of June 2026, whose weights were not released.
- [[Doubao-Seed-2.1-turbo]] (trained-model) — ByteDance Seed's closed model of June 2026, whose weights were not released.
- [[Doubao-Seed-2.1-lite]] (trained-model) — ByteDance Seed's closed model of September 2026, whose weights were not released.

## Carnegie Mellon and Princeton

### Mamba

- [[Mamba-2.8B]] (trained-model) — the largest Mamba language model of the original paper, 2023.

## Cohere

### Generation models and Command

- [[Cohere small]] (trained-model) — Cohere's closed model of March 2022, whose weights were not released.
- [[Cohere medium]] (trained-model) — Cohere's closed model of March 2022, whose weights were not released.
- [[Cohere large]] (trained-model) — Cohere's closed model of March 2022, whose weights were not released.
- [[Cohere xlarge]] (trained-model) — Cohere's closed model of March 2022, whose weights were not released.
- [[Cohere Command]] (trained-model) — Cohere's closed model of November 2022, whose weights were not released.
- [[Cohere Command Light]] (trained-model) — Cohere's closed model of April 2023, whose weights were not released.
- [[Command R]] (trained-model) — Cohere's model for retrieval and tool use, 2024.
- [[Command R Plus]] (trained-model) — Cohere's model of April 2024, with weights released for research.
- [[Command R7B]] (trained-model) — Cohere's model, on Hugging Face as CohereLabs/c4ai-command-r7b-12-2024.
- [[Command A]] (trained-model) — Cohere's model, on Hugging Face as CohereLabs/c4ai-command-a-03-2025.
- [[Command A Vision]] (trained-model) — Cohere's vision-language model, on Hugging Face as CohereLabs/command-a-vision-07-2025.
- [[Command A Reasoning]] (trained-model) — Cohere's reasoning model, on Hugging Face as CohereLabs/command-a-reasoning-08-2025.
- [[Command A Plus]] (trained-model) — Cohere's model, on Hugging Face as CohereLabs/command-a-plus-05-2026-bf16.

### Aya

- [[Aya 101]] (trained-model) — Cohere's model, on Hugging Face as CohereLabs/aya-101.
- [[Aya 23]] (trained-model) — Cohere's multilingual model for 23 languages, 2024.
- [[Aya Expanse 8B]] (trained-model) — Cohere's model, on Hugging Face as CohereLabs/aya-expanse-8b.
- [[Aya Expanse 32B]] (trained-model) — Cohere's model, on Hugging Face as CohereLabs/aya-expanse-32b.
- [[Aya Vision 8B]] (trained-model) — Cohere's vision-language model, on Hugging Face as CohereLabs/aya-vision-8b.
- [[Aya Vision 32B]] (trained-model) — Cohere's vision-language model, on Hugging Face as CohereLabs/aya-vision-32b.

## Databricks and MosaicML

### MPT and DBRX

- [[MPT-7B]] (trained-model) — MosaicML's model of May 2023, on Hugging Face as mosaicml/mpt-7b.
- [[DBRX]] (trained-model) — Databricks' mixture-of-experts model of March 2024, on Hugging Face as databricks/dbrx-base.

## DeepSeek

### DeepSeek LLM and DeepSeek-Coder

- [[DeepSeek LLM 7B]] (trained-model) — DeepSeek's model, on Hugging Face as deepseek-ai/deepseek-llm-7b-chat.
- [[DeepSeek LLM 67B]] (trained-model) — DeepSeek's first dense model, of January 2024, on Hugging Face as deepseek-ai/deepseek-llm-67b-base.
- [[DeepSeek-Coder 1.3B]] (trained-model) — DeepSeek's code model, on Hugging Face as deepseek-ai/deepseek-coder-1.3b-instruct.
- [[DeepSeek-Coder 6.7B]] (trained-model) — DeepSeek's code model, on Hugging Face as deepseek-ai/deepseek-coder-6.7b-instruct.
- [[DeepSeek-Coder 33B]] (trained-model) — DeepSeek's code model of November 2023.
- [[DeepSeekMoE 16B]] (trained-model) — DeepSeek's model, on Hugging Face as deepseek-ai/deepseek-moe-16b-base.
- [[DeepSeekMath 7B]] (trained-model) — DeepSeek's mathematics model of February 2024, the paper that introduced GRPO.
- [[DeepSeek-VL 1.3B]] (trained-model) — DeepSeek's vision-language model, on Hugging Face as deepseek-ai/deepseek-vl-1.3b-chat.
- [[DeepSeek-VL 7B]] (trained-model) — DeepSeek's vision-language model, on Hugging Face as deepseek-ai/deepseek-vl-7b-chat.

### DeepSeek-V2

- [[DeepSeek-V2]] (trained-model) — DeepSeek's model, on Hugging Face as deepseek-ai/DeepSeek-V2.
- [[DeepSeek-V2-Lite]] (trained-model) — DeepSeek's model, on Hugging Face as deepseek-ai/DeepSeek-V2-Lite.
- [[DeepSeek-Coder-V2-Lite]] (trained-model) — DeepSeek's code model, on Hugging Face as deepseek-ai/DeepSeek-Coder-V2-Lite-Instruct.
- [[DeepSeek-Coder-V2]] (trained-model) — DeepSeek's mixture-of-experts code model of June 2024.
- [[DeepSeek-V2.5]] (trained-model) — DeepSeek's model, on Hugging Face as deepseek-ai/DeepSeek-V2.5.
- [[DeepSeek-Prover-V1.5]] (trained-model) — DeepSeek's theorem-proving model, on Hugging Face as deepseek-ai/DeepSeek-Prover-V1.5-RL.
- [[DeepSeek-VL2-Tiny]] (trained-model) — DeepSeek's vision-language model, on Hugging Face as deepseek-ai/deepseek-vl2-tiny.
- [[DeepSeek-VL2-Small]] (trained-model) — DeepSeek's vision-language model, on Hugging Face as deepseek-ai/deepseek-vl2-small.
- [[DeepSeek-VL2]] (trained-model) — DeepSeek's mixture-of-experts vision-language model, 2024.
- [[Janus-1.3B]] (trained-model) — DeepSeek's model that both reads and generates images, on Hugging Face as deepseek-ai/Janus-1.3B.
- [[JanusFlow-1.3B]] (trained-model) — DeepSeek's model that both reads and generates images, on Hugging Face as deepseek-ai/JanusFlow-1.3B.
- [[Janus-Pro-1B]] (trained-model) — DeepSeek's model that both reads and generates images, on Hugging Face as deepseek-ai/Janus-Pro-1B.
- [[Janus-Pro]] (trained-model) — DeepSeek's model that both reads and generates images, 2025.

### DeepSeek-V3 and R1

- [[DeepSeek-V3]] (trained-model) — DeepSeek's model, on Hugging Face as deepseek-ai/DeepSeek-V3.
- [[DeepSeek-R1-Zero]] (trained-model) — DeepSeek-V3 trained with reinforcement learning alone, without supervised fine-tuning, 2025.
- [[DeepSeek-R1]] (trained-model) — DeepSeek's model, on Hugging Face as deepseek-ai/DeepSeek-R1.
- [[DeepSeek-R1-Distill-Qwen-1.5B]] (trained-model) — DeepSeek's reasoning model distilled from DeepSeek-R1, on Hugging Face as deepseek-ai/DeepSeek-R1-Distill-Qwen-1.5B.
- [[DeepSeek-R1-Distill-Qwen-7B]] (trained-model) — DeepSeek's reasoning model distilled from DeepSeek-R1, on Hugging Face as deepseek-ai/DeepSeek-R1-Distill-Qwen-7B.
- [[DeepSeek-R1-Distill-Llama-8B]] (trained-model) — DeepSeek's reasoning model distilled from DeepSeek-R1, on Hugging Face as deepseek-ai/DeepSeek-R1-Distill-Llama-8B.
- [[DeepSeek-R1-Distill-Qwen-14B]] (trained-model) — DeepSeek's reasoning model distilled from DeepSeek-R1, on Hugging Face as deepseek-ai/DeepSeek-R1-Distill-Qwen-14B.
- [[DeepSeek-R1-Distill-Qwen-32B]] (trained-model) — a Qwen model fine-tuned on the reasoning traces of DeepSeek-R1, 2025.
- [[DeepSeek-R1-Distill-Llama-70B]] (trained-model) — DeepSeek's reasoning model distilled from DeepSeek-R1, on Hugging Face as deepseek-ai/DeepSeek-R1-Distill-Llama-70B.
- [[DeepSeek-R1-0528-Qwen3-8B]] (trained-model) — DeepSeek's reasoning model distilled from DeepSeek-R1, on Hugging Face as deepseek-ai/DeepSeek-R1-0528-Qwen3-8B.
- [[DeepSeek-Prover-V2-7B]] (trained-model) — DeepSeek's theorem-proving model, on Hugging Face as deepseek-ai/DeepSeek-Prover-V2-7B.
- [[DeepSeek-Prover-V2]] (trained-model) — DeepSeek's theorem prover for Lean 4 of April 2025.
- [[DeepSeek-V3.1]] (trained-model) — DeepSeek's model, on Hugging Face as deepseek-ai/DeepSeek-V3.1.
- [[DeepSeek-V3.1-Terminus]] (trained-model) — DeepSeek's model, on Hugging Face as deepseek-ai/DeepSeek-V3.1-Terminus.
- [[DeepSeek-V3.2-Exp]] (trained-model) — DeepSeek's model, on Hugging Face as deepseek-ai/DeepSeek-V3.2-Exp.
- [[DeepSeek-V3.2]] (trained-model) — DeepSeek's model, on Hugging Face as deepseek-ai/DeepSeek-V3.2.
- [[DeepSeek-V3.2-Speciale]] (trained-model) — DeepSeek's reasoning model, on Hugging Face as deepseek-ai/DeepSeek-V3.2-Speciale.
- [[DeepSeek-Math-V2]] (trained-model) — DeepSeek's mathematics model, on Hugging Face as deepseek-ai/DeepSeek-Math-V2.

### DeepSeek-V4

- [[DeepSeek-V4-Flash]] (trained-model) — DeepSeek's model, on Hugging Face as deepseek-ai/DeepSeek-V4-Flash.
- [[DeepSeek-V4-Pro]] (trained-model) — DeepSeek's model, on Hugging Face as deepseek-ai/DeepSeek-V4-Pro.
- [[DeepSeek-V4.1-Flash]] (trained-model) — DeepSeek's model, on Hugging Face as deepseek-ai/DeepSeek-V4.1-Flash.
- [[DeepSeek-V4-Flash-Vision-Exp]] (trained-model) — DeepSeek's vision-language model, on Hugging Face as deepseek-ai/DeepSeek-V4-Flash-Vision-Exp.

## EleutherAI

### GPT-Neo and Pythia

- [[GPT-Neo]] (trained-model) — EleutherAI's GPT-3-like models trained on the Pile, 2021.
- [[GPT-J-6B]] (trained-model) — EleutherAI's model of 2021, on Hugging Face as EleutherAI/gpt-j-6b.
- [[GPT-NeoX-20B]] (trained-model) — EleutherAI's model of 2022, on Hugging Face as EleutherAI/gpt-neox-20b.
- [[Pythia]] (trained-model) — EleutherAI's model, on Hugging Face as EleutherAI/pythia-12b, a suite of models with their training checkpoints.
- [[Llemma 7B]] (trained-model) — EleutherAI's mathematics model, on Hugging Face as EleutherAI/llemma_7b.
- [[Llemma 34B]] (trained-model) — EleutherAI's mathematics model, on Hugging Face as EleutherAI/llemma_34b.

## Google and DeepMind

### Encoders

- [[BERT]] (trained-model) — Google's model, on Hugging Face as google-bert/bert-large-uncased, the bidirectional encoder of 2018.
- [[ALBERT]] (trained-model) — Google's lite BERT with factorized embeddings and parameters shared across layers, 2019.
- [[ELECTRA]] (trained-model) — Google's encoder of 2020 pretrained by replaced-token detection.
- [[XLNet]] (trained-model) — Google and CMU's permutation language model built on Transformer-XL, 2019.

### Sequence-to-sequence models

- [[T5]] (trained-model) — Google's model, on Hugging Face as google-t5/t5-11b, the encoder-decoder text-to-text transformer.
- [[Switch Transformer]] (trained-model) — Google's sparse mixture-of-experts model with one expert per token, 2021.
- [[mT5]] (trained-model) — Google's multilingual T5, 2020.
- [[ByT5]] (trained-model) — Google's byte-level T5 that reads raw bytes without a tokenizer, 2021.
- [[Flan-T5]] (trained-model) — Google's instruction-tuned T5 of 2022, on Hugging Face as google/flan-t5-xxl.
- [[UL2]] (trained-model) — Google's 20-billion-parameter model of 2022 trained with a mixture of denoisers.

### Decoders before Gemini

- [[LaMDA]] (trained-model) — Google's dialogue model of 2022, with weights not released.
- [[GLaM]] (trained-model) — Google's generalist mixture-of-experts language model, 2021.
- [[PaLM]] (trained-model) — Google's 540-billion-parameter model of 2022, with weights not released.
- [[Gopher]] (trained-model) — DeepMind's 280-billion-parameter model of 2021, with weights not released.
- [[Chinchilla]] (trained-model) — DeepMind's compute-optimal 70-billion-parameter model of 2022, with weights not released.
- [[Flamingo]] (trained-model) — DeepMind's visual language model of 2022 for few-shot learning from interleaved images and text; its weights are not released.
- [[PaLM 2]] (trained-model) — Google's model of May 2023.
- [[Codey]] (trained-model) — Google's closed model of May 2023, whose weights were not released.

### Gemini

- [[Gemini 1.0 Pro]] (trained-model) — Google's closed model of December 2023, whose weights were not released.
- [[Gemini 1.0 Nano]] (trained-model) — Google's closed model of December 2023, whose weights were not released.
- [[Gemini 1.0 Ultra]] (trained-model) — Google's largest model of the first Gemini generation, of December 2023.
- [[Gemini 1.5 Pro]] (trained-model) — Google's mixture-of-experts model with a context of a million tokens, of February 2024.
- [[Gemini 1.5 Flash]] (trained-model) — Google's closed model of May 2024, whose weights were not released.
- [[Gemini 1.5 Flash-8B]] (trained-model) — Google's closed model of August 2024, whose weights were not released.
- [[Gemini 2.0 Flash]] (trained-model) — Google's model of December 2024.
- [[Gemini 2.0 Flash Thinking]] (trained-model) — Google's closed model of December 2024, whose weights were not released.
- [[Gemini 2.0 Pro]] (trained-model) — Google's closed model of February 2025, whose weights were not released.
- [[Gemini 2.0 Flash-Lite]] (trained-model) — Google's closed model of February 2025, whose weights were not released.
- [[Gemini 2.5 Pro]] (trained-model) — Google's reasoning model of March 2025.
- [[Gemini 2.5 Flash]] (trained-model) — Google's hybrid reasoning model of 2025.
- [[Gemini Diffusion]] (trained-model) — Google's closed model of May 2025, whose weights were not released.
- [[Gemini 2.5 Flash-Lite]] (trained-model) — Google's closed model of June 2025, whose weights were not released.
- [[Gemini 3 Pro]] (trained-model) — Google's model of November 2025.
- [[Gemini 3 Flash]] (trained-model) — Google's closed model of December 2025, whose weights were not released.
- [[Gemini 3.1 Pro]] (trained-model) — Google's closed model of February 2026, whose weights were not released.
- [[Gemini 3.1 Flash-Lite]] (trained-model) — Google's closed model of March 2026, whose weights were not released.
- [[Gemini 3.5 Flash]] (trained-model) — Google's closed model of May 2026, whose weights were not released.
- [[Gemini 3.6 Flash]] (trained-model) — Google's closed model of July 2026, whose weights were not released.
- [[Gemini 3.5 Flash-Lite]] (trained-model) — Google's closed model of July 2026, whose weights were not released.
- [[Gemini 3.7 Flash]] (trained-model) — Google's closed model of August 2026, whose weights were not released.
- [[Gemini 3.8 Flash]] (trained-model) — Google's closed model of September 2026, whose weights were not released.

### Gemini 4

- [[Gemini 4 Argon]] (trained-model) — Google's closed model of September 2026, whose weights were not released.
- [[Gemini 4 Carbon]] (trained-model) — Google's closed model of October 2026, whose weights were not released.
- [[Gemini 4 Hydrogen]] (trained-model) — Google's closed model of November 2026, whose weights were not released.
- [[Gemini 4 Neon]] (trained-model) — Google's closed model of November 2026, whose weights were not released.

### Gemma

- [[Gemma 2B]] (trained-model) — the small first-generation Gemma model, 2024.
- [[Gemma 7B]] (trained-model) — Google's model, on Hugging Face as google/gemma-7b.
- [[CodeGemma 2B]] (trained-model) — Google's code model, on Hugging Face as google/codegemma-2b.
- [[CodeGemma 7B]] (trained-model) — Google's code model of April 2024.
- [[RecurrentGemma 2B]] (trained-model) — the Gemma model built on the Griffin recurrence, 2024.
- [[RecurrentGemma 9B]] (trained-model) — Google's model, on Hugging Face as google/recurrentgemma-9b.
- [[PaliGemma]] (trained-model) — Google's vision-language model built on Gemma and SigLIP, 2024.

### Gemma 2

- [[Gemma 2 2B]] (trained-model) — the smallest Gemma 2 model, 2024.
- [[Gemma 2 9B]] (trained-model) — Google's model of June 2024, on Hugging Face as google/gemma-2-9b.
- [[Gemma 2 27B]] (trained-model) — Google's model, on Hugging Face as google/gemma-2-27b.
- [[PaliGemma 2 3B]] (trained-model) — Google's vision-language model, on Hugging Face as google/paligemma2-3b-pt-224.
- [[PaliGemma 2 10B]] (trained-model) — Google's vision-language model, on Hugging Face as google/paligemma2-10b-pt-224.
- [[PaliGemma 2 28B]] (trained-model) — Google's vision-language model, on Hugging Face as google/paligemma2-28b-pt-448.

### Gemma 3

- [[Gemma 3 270M]] (trained-model) — Google's model, on Hugging Face as google/gemma-3-270m.
- [[Gemma 3 1B]] (trained-model) — Google's smallest Gemma 3 model, of March 2025, on Hugging Face as google/gemma-3-1b-pt.
- [[Gemma 3 4B]] (trained-model) — the small Gemma 3 model that reads images, 2025.
- [[Gemma 3 12B]] (trained-model) — the middle Gemma 3 model, 2025.
- [[Gemma 3 27B]] (trained-model) — Google's model, on Hugging Face as google/gemma-3-27b-pt.
- [[Gemma 3n E2B]] (trained-model) — Google's model, on Hugging Face as google/gemma-3n-E2B-it.
- [[Gemma 3n E4B]] (trained-model) — Google's model, on Hugging Face as google/gemma-3n-E4B.

### Gemma 4

- [[Gemma 4 E2B]] (trained-model) — Google's model, on Hugging Face as google/gemma-4-E2B-it.
- [[Gemma 4 E4B]] (trained-model) — Google's model, on Hugging Face as google/gemma-4-E4B-it.
- [[Gemma 4 12B]] (trained-model) — Google's model, on Hugging Face as google/gemma-4-12B-it.
- [[Gemma 4 26B A4B]] (trained-model) — Google's model, on Hugging Face as google/gemma-4-26B-A4B.
- [[Gemma 4 31B]] (trained-model) — Google's model, on Hugging Face as google/gemma-4-31B.

## Hugging Face

### Distilled and aligned models

- [[DistilBERT]] (trained-model) — Hugging Face's BERT distilled into half the layers, 2019.
- [[Zephyr 7B]] (trained-model) — Hugging Face's Mistral 7B aligned with direct preference optimization, 2023.

### SmolLM

- [[SmolLM-135M]] (trained-model) — Hugging Face's model, on Hugging Face as HuggingFaceTB/SmolLM-135M.
- [[SmolLM-1.7B]] (trained-model) — Hugging Face's model, on Hugging Face as HuggingFaceTB/SmolLM-1.7B.
- [[SmolLM2-135M]] (trained-model) — Hugging Face's model, on Hugging Face as HuggingFaceTB/SmolLM2-135M-Instruct.
- [[SmolLM2-360M]] (trained-model) — Hugging Face's model, on Hugging Face as HuggingFaceTB/SmolLM2-360M-Instruct.
- [[SmolLM2-1.7B]] (trained-model) — Hugging Face's small model of November 2024.
- [[SmolLM3-3B]] (trained-model) — Hugging Face's model, on Hugging Face as HuggingFaceTB/SmolLM3-3B.

### Idefics and SmolVLM

- [[Idefics2 8B]] (trained-model) — Hugging Face's open vision-language model of 2024, on Hugging Face as HuggingFaceM4/idefics2-8b.
- [[SmolVLM-256M]] (trained-model) — Hugging Face's vision-language model, on Hugging Face as HuggingFaceTB/SmolVLM-256M-Instruct.
- [[SmolVLM-500M]] (trained-model) — Hugging Face's vision-language model, on Hugging Face as HuggingFaceTB/SmolVLM-500M-Instruct.
- [[SmolVLM-2.2B]] (trained-model) — Hugging Face's vision-language model, on Hugging Face as HuggingFaceTB/SmolVLM-Instruct.

## IBM

### Granite

- [[Granite Code 3B]] (trained-model) — IBM's code model, on Hugging Face as ibm-granite/granite-3b-code-instruct-2k.
- [[Granite Code 8B]] (trained-model) — IBM's code model, on Hugging Face as ibm-granite/granite-8b-code-instruct-4k.
- [[Granite Code 20B]] (trained-model) — IBM's code model, on Hugging Face as ibm-granite/granite-20b-code-instruct-8k.
- [[Granite Code 34B]] (trained-model) — IBM's code model, on Hugging Face as ibm-granite/granite-34b-code-instruct-8k.
- [[Granite 3.0 2B]] (trained-model) — IBM's model, on Hugging Face as ibm-granite/granite-3.0-2b-instruct.
- [[Granite 3.0 8B]] (trained-model) — IBM's open model for enterprise use, 2024.
- [[Granite 3.0 1B-A400M]] (trained-model) — IBM's mixture-of-experts model, on Hugging Face as ibm-granite/granite-3.0-1b-a400m-instruct.
- [[Granite 3.0 3B-A800M]] (trained-model) — IBM's mixture-of-experts model, on Hugging Face as ibm-granite/granite-3.0-3b-a800m-instruct.
- [[Granite 3.1 8B]] (trained-model) — IBM's model, on Hugging Face as ibm-granite/granite-3.1-8b-instruct.
- [[Granite 3.2 8B]] (trained-model) — IBM's model, on Hugging Face as ibm-granite/granite-3.2-8b-instruct.
- [[Granite 3.3 2B]] (trained-model) — IBM's model, on Hugging Face as ibm-granite/granite-3.3-2b-instruct.
- [[Granite 3.3 8B]] (trained-model) — IBM's model, on Hugging Face as ibm-granite/granite-3.3-8b-instruct.
- [[Granite Vision 3.2 2B]] (trained-model) — IBM's vision-language model, on Hugging Face as ibm-granite/granite-vision-3.2-2b.

### Granite 4

- [[Granite 4.0-H-350M]] (trained-model) — IBM's model, on Hugging Face as ibm-granite/granite-4.0-h-350m.
- [[Granite 4.0-H-1B]] (trained-model) — IBM's model, on Hugging Face as ibm-granite/granite-4.0-h-1b.
- [[Granite 4.0-Micro]] (trained-model) — IBM's model, on Hugging Face as ibm-granite/granite-4.0-micro.
- [[Granite 4.0-H-Micro]] (trained-model) — IBM's model, on Hugging Face as ibm-granite/granite-4.0-h-micro.
- [[Granite 4.0-H-Tiny]] (trained-model) — IBM's model, on Hugging Face as ibm-granite/granite-4.0-h-tiny.
- [[Granite 4.0-H-Small]] (trained-model) — IBM's model, on Hugging Face as ibm-granite/granite-4.0-h-small.
- [[Granite 4.1 3B]] (trained-model) — IBM's model, on Hugging Face as ibm-granite/granite-4.1-3b.
- [[Granite 4.1 8B]] (trained-model) — IBM's model, on Hugging Face as ibm-granite/granite-4.1-8b.
- [[Granite 4.1 30B]] (trained-model) — IBM's model, on Hugging Face as ibm-granite/granite-4.1-30b.
- [[Granite 4.2 3B]] (trained-model) — IBM's model, on Hugging Face as ibm-granite/granite-4.2-3b.
- [[Granite 4.2 8B]] (trained-model) — IBM's model, on Hugging Face as ibm-granite/granite-4.2-8b.
- [[Granite 4.2 30B]] (trained-model) — IBM's model, on Hugging Face as ibm-granite/granite-4.2-30b.

## Inclusion AI (Ant Group)

### Ling and Ring

- [[Ling-mini-2.0]] (trained-model) — Inclusion AI's model, on Hugging Face as inclusionAI/Ling-mini-2.0.
- [[Ling-flash-2.0]] (trained-model) — Inclusion AI's model, on Hugging Face as inclusionAI/Ling-flash-2.0.
- [[Ling-1T]] (trained-model) — Ant Group's inclusionAI's model, on Hugging Face as inclusionAI/Ling-1T.
- [[Ring-1T]] (trained-model) — Inclusion AI's reasoning model, on Hugging Face as inclusionAI/Ring-1T.
- [[Ling-2.5-1T]] (trained-model) — Inclusion AI's model, on Hugging Face as inclusionAI/Ling-2.5-1T.
- [[Ring-2.5-1T]] (trained-model) — Inclusion AI's reasoning model, on Hugging Face as inclusionAI/Ring-2.5-1T.
- [[Ling-2.6-flash]] (trained-model) — Inclusion AI's model, on Hugging Face as inclusionAI/Ling-2.6-flash.
- [[Ling-2.6-1T]] (trained-model) — Inclusion AI's model, on Hugging Face as inclusionAI/Ling-2.6-1T.
- [[Ling-3.0-tiny]] (trained-model) — Inclusion AI's model, on Hugging Face as inclusionAI/Ling-3.0-tiny.
- [[Ling-3.0-flash]] (trained-model) — Inclusion AI's model, on Hugging Face as inclusionAI/Ling-3.0-flash.
- [[Ling-3.2-air]] (trained-model) — Inclusion AI's model, on Hugging Face as inclusionAI/Ling-3.2-air.
- [[Ling-3.2-flash]] (trained-model) — Inclusion AI's model, on Hugging Face as inclusionAI/Ling-3.2-flash.
- [[LLaDA2.1-mini]] (trained-model) — Inclusion AI's diffusion language model, on Hugging Face as inclusionAI/LLaDA2.1-mini.

## Inflection AI

### Inflection

- [[Inflection-1]] (trained-model) — Inflection AI's closed model of June 2023, whose weights were not released.
- [[Inflection-2]] (trained-model) — Inflection AI's closed model of November 2023, whose weights were not released.
- [[Inflection-2.5]] (trained-model) — Inflection AI's closed model of March 2024, whose weights were not released.
- [[Inflection-3 Pi]] (trained-model) — Inflection AI's closed model of October 2024, whose weights were not released.
- [[Inflection-3 Productivity]] (trained-model) — Inflection AI's closed model of October 2024, whose weights were not released.

## LG AI Research

### EXAONE

- [[EXAONE 3.0 7.8B]] (trained-model) — LG AI Research's model, on Hugging Face as LGAI-EXAONE/EXAONE-3.0-7.8B-Instruct.
- [[EXAONE 3.5 2.4B]] (trained-model) — LG AI Research's model, on Hugging Face as LGAI-EXAONE/EXAONE-3.5-2.4B-Instruct.
- [[EXAONE 3.5 7.8B]] (trained-model) — LG AI Research's model, on Hugging Face as LGAI-EXAONE/EXAONE-3.5-7.8B-Instruct.
- [[EXAONE 3.5 32B]] (trained-model) — LG AI Research's model, on Hugging Face as LGAI-EXAONE/EXAONE-3.5-32B-Instruct.
- [[EXAONE Deep 32B]] (trained-model) — LG AI Research's reasoning model, on Hugging Face as LGAI-EXAONE/EXAONE-Deep-32B.
- [[EXAONE 4.0 1.2B]] (trained-model) — LG AI Research's model, on Hugging Face as LGAI-EXAONE/EXAONE-4.0-1.2B.
- [[EXAONE 4.0 32B]] (trained-model) — LG AI Research's model, on Hugging Face as LGAI-EXAONE/EXAONE-4.0-32B.
- [[K-EXAONE 236B-A23B]] (trained-model) — LG AI Research's model, on Hugging Face as LGAI-EXAONE/K-EXAONE-236B-A23B.
- [[EXAONE 4.5 33B]] (trained-model) — LG AI Research's model, on Hugging Face as LGAI-EXAONE/EXAONE-4.5-33B.
- [[K-EXAONE 2.0 750B-A37B]] (trained-model) — LG AI Research's model, on Hugging Face as LGAI-EXAONE/K-EXAONE-2.0-750B-A37B.

## Liquid AI

### LFM

- [[LFM2-350M]] (trained-model) — Liquid AI's model, on Hugging Face as LiquidAI/LFM2-350M.
- [[LFM2-700M]] (trained-model) — Liquid AI's model, on Hugging Face as LiquidAI/LFM2-700M.
- [[LFM2-1.2B]] (trained-model) — Liquid AI's model, on Hugging Face as LiquidAI/LFM2-1.2B.
- [[LFM2-2.6B]] (trained-model) — Liquid AI's model, on Hugging Face as LiquidAI/LFM2-2.6B.
- [[LFM2-8B-A1B]] (trained-model) — Liquid AI's model, on Hugging Face as LiquidAI/LFM2-8B-A1B.
- [[LFM2-24B-A2B]] (trained-model) — Liquid AI's model, on Hugging Face as LiquidAI/LFM2-24B-A2B.
- [[LFM2-VL-1.6B]] (trained-model) — Liquid AI's vision-language model, on Hugging Face as LiquidAI/LFM2-VL-1.6B.
- [[LFM2.5-1.2B]] (trained-model) — Liquid AI's model, on Hugging Face as LiquidAI/LFM2.5-1.2B-Instruct.
- [[LFM2.5-8B-A1B]] (trained-model) — Liquid AI's model, on Hugging Face as LiquidAI/LFM2.5-8B-A1B.
- [[LFM2.5-24B-A2B]] (trained-model) — Liquid AI's model, on Hugging Face as LiquidAI/LFM2.5-24B-A2B.
- [[LFM3-1.7B]] (trained-model) — Liquid AI's model, on Hugging Face as LiquidAI/LFM3-1.7B.

## LMSYS

### Vicuna

- [[Vicuna-13B]] (trained-model) — LMSYS's LLaMA fine-tuned on shared conversations, 2023.

## Meituan

### LongCat

- [[LongCat-Flash]] (trained-model) — Meituan's model, on Hugging Face as meituan-longcat/LongCat-Flash-Chat.
- [[LongCat-Flash-Lite]] (trained-model) — Meituan's model, on Hugging Face as meituan-longcat/LongCat-Flash-Lite.
- [[LongCat-2.0]] (trained-model) — Meituan's model, on Hugging Face as meituan-longcat/LongCat-2.0.
- [[LongCat-2.5]] (trained-model) — Meituan's model, on Hugging Face as meituan-longcat/LongCat-2.5.

## Meta

### Encoders and sequence-to-sequence models

- [[RoBERTa]] (trained-model) — Meta's robustly optimized BERT of 2019, on Hugging Face as FacebookAI/roberta-large.
- [[BART]] (trained-model) — Meta's denoising sequence-to-sequence model of 2019, on Hugging Face as facebook/bart-large.
- [[XLM-RoBERTa]] (trained-model) — Meta's multilingual RoBERTa trained on CommonCrawl in 100 languages, 2019.

### OPT and Galactica

- [[OPT-175B]] (trained-model) — Meta's model, on Hugging Face as facebook/opt-66b (the largest checkpoint on request only).
- [[Galactica]] (trained-model) — Meta's scientific language model of 2022, on Hugging Face as facebook/galactica-120b.

### LLaMA and Llama 2

- [[LLaMA]] (trained-model) — Meta's model of February 2023, the first of the series.
- [[Llama 2 7B]] (trained-model) — Meta's model, on Hugging Face as meta-llama/Llama-2-7b-hf.
- [[Llama 2 13B]] (trained-model) — Meta's model, on Hugging Face as meta-llama/Llama-2-13b-chat-hf.
- [[Llama 2 70B]] (trained-model) — Meta's model, on Hugging Face as meta-llama/Llama-2-70b-hf.
- [[Code Llama 7B]] (trained-model) — Meta's code model, on Hugging Face as meta-llama/CodeLlama-7b-Instruct-hf.
- [[Code Llama 13B]] (trained-model) — Meta's code model, on Hugging Face as meta-llama/CodeLlama-13b-Instruct-hf.
- [[Code Llama 34B]] (trained-model) — Meta's code model of 2023, on Hugging Face as meta-llama/CodeLlama-34b-hf.
- [[Code Llama 70B]] (trained-model) — Meta's code model, on Hugging Face as meta-llama/CodeLlama-70b-Instruct-hf.

### Llama 3

- [[Llama 3 8B]] (trained-model) — the small Llama 3 model, 2024.
- [[Llama 3 70B]] (trained-model) — Meta's model of April 2024, on Hugging Face as meta-llama/Meta-Llama-3-70B.
- [[Llama 3.1 8B]] (trained-model) — Meta's model, on Hugging Face as meta-llama/Llama-3.1-8B.
- [[Llama 3.1 70B]] (trained-model) — the middle Llama 3.1 model, 2024.
- [[Llama 3.1 405B]] (trained-model) — Meta's model, on Hugging Face as meta-llama/Llama-3.1-405B.
- [[Llama 3.2 1B]] (trained-model) — Meta's small model of September 2024, on Hugging Face as meta-llama/Llama-3.2-1B.
- [[Llama 3.2 3B]] (trained-model) — the small Llama 3.2 text model, 2024.
- [[Llama 3.2 11B Vision]] (trained-model) — the Llama 3.2 model that reads images, 2024.
- [[Llama 3.2 90B Vision]] (trained-model) — Meta's vision-language model, on Hugging Face as meta-llama/Llama-3.2-90B-Vision-Instruct.
- [[Llama 3.3 70B]] (trained-model) — Meta's model of December 2024, on Hugging Face as meta-llama/Llama-3.3-70B-Instruct.

### Llama 4

- [[Llama 4 Scout]] (trained-model) — Meta's model, on Hugging Face as meta-llama/Llama-4-Scout-17B-16E.
- [[Llama 4 Maverick]] (trained-model) — Meta's model, on Hugging Face as meta-llama/Llama-4-Maverick-17B-128E.

## Microsoft

### Encoders and Turing

- [[DeBERTa]] (trained-model) — Microsoft's encoder of 2020 with disentangled attention.
- [[Megatron-Turing NLG 530B]] (trained-model) — Microsoft and NVIDIA's 530-billion-parameter model of 2021, with weights not released.

### Phi

- [[Phi-1]] (trained-model) — Microsoft's 1.3-billion-parameter code model of 2023, trained on textbook-quality data.
- [[Phi-1.5]] (trained-model) — Microsoft's small model trained mostly on synthetic text, 2023.
- [[Phi-2]] (trained-model) — Microsoft's 2.7-billion-parameter model of December 2023, on Hugging Face as microsoft/phi-2.
- [[Phi-3-mini]] (trained-model) — Microsoft's 3.8-billion-parameter model of April 2024.
- [[Phi-3-small]] (trained-model) — Microsoft's model, on Hugging Face as microsoft/Phi-3-small-8k-instruct.
- [[Phi-3-medium]] (trained-model) — Microsoft's 14-billion-parameter Phi-3 model, 2024.
- [[Phi-3-vision]] (trained-model) — Microsoft's vision-language model, on Hugging Face as microsoft/Phi-3-vision-128k-instruct.
- [[Phi-3.5-mini]] (trained-model) — Microsoft's model, on Hugging Face as microsoft/Phi-3.5-mini-instruct.
- [[Phi-3.5-MoE]] (trained-model) — Microsoft's model, on Hugging Face as microsoft/Phi-3.5-MoE-instruct.
- [[Phi-3.5-vision]] (trained-model) — Microsoft's vision-language model, on Hugging Face as microsoft/Phi-3.5-vision-instruct.
- [[Phi-4]] (trained-model) — Microsoft's model, on Hugging Face as microsoft/phi-4.
- [[Phi-4-mini]] (trained-model) — Microsoft's small model of February 2025.
- [[Phi-4-multimodal]] (trained-model) — Microsoft's model that reads text, images, audio and video, on Hugging Face as microsoft/Phi-4-multimodal-instruct.
- [[Phi-4-reasoning]] (trained-model) — Phi-4 fine-tuned to reason, 2025.
- [[Phi-4-reasoning-plus]] (trained-model) — Microsoft's reasoning model, on Hugging Face as microsoft/Phi-4-reasoning-plus.
- [[Phi-4-mini-flash-reasoning]] (trained-model) — Microsoft's reasoning model, on Hugging Face as microsoft/Phi-4-mini-flash-reasoning.
- [[Phi-tiny-MoE]] (trained-model) — Microsoft's mixture-of-experts model, on Hugging Face as microsoft/Phi-tiny-MoE-instruct.
- [[Phi-mini-MoE]] (trained-model) — Microsoft's mixture-of-experts model, on Hugging Face as microsoft/Phi-mini-MoE-instruct.
- [[Phi-4-reasoning-vision-15B]] (trained-model) — Microsoft's vision-language reasoning model, on Hugging Face as microsoft/Phi-4-reasoning-vision-15B.

### Other models

- [[Orca 2 7B]] (trained-model) — Microsoft's model, on Hugging Face as microsoft/Orca-2-7b.
- [[Orca 2 13B]] (trained-model) — Microsoft's model, on Hugging Face as microsoft/Orca-2-13b.
- [[GRIN-MoE]] (trained-model) — Microsoft's mixture-of-experts model, on Hugging Face as microsoft/GRIN-MoE.
- [[BitNet b1.58 2B4T]] (trained-model) — Microsoft's model, on Hugging Face as microsoft/bitnet-b1.58-2B-4T.

### MAI

- [[MAI-1-preview]] (trained-model) — Microsoft's closed model of August 2025, whose weights were not released.
- [[MAI Code 1 Flash]] (trained-model) — Microsoft's closed model of June 2026, whose weights were not released.
- [[MAI Thinking 1]] (trained-model) — Microsoft's closed model of June 2026, whose weights were not released.
- [[MAI Code 1.1 Flash]] (trained-model) — Microsoft's closed model of August 2026, whose weights were not released.
- [[MAI Code 2]] (trained-model) — Microsoft's closed model of November 2026, whose weights were not released.
- [[MAI Code 2 Flash]] (trained-model) — Microsoft's closed model of November 2026, whose weights were not released.

## MiniMax

### MiniMax

- [[MiniMax-Text-01]] (trained-model) — MiniMax's model, on Hugging Face as MiniMaxAI/MiniMax-Text-01.
- [[MiniMax-VL-01]] (trained-model) — MiniMax's vision-language model, on Hugging Face as MiniMaxAI/MiniMax-VL-01.
- [[MiniMax-M1]] (trained-model) — MiniMax's model, on Hugging Face as MiniMaxAI/MiniMax-M1-80k.
- [[MiniMax-M2]] (trained-model) — MiniMax's model, on Hugging Face as MiniMaxAI/MiniMax-M2.
- [[MiniMax-M2.1]] (trained-model) — MiniMax's model, on Hugging Face as MiniMaxAI/MiniMax-M2.1.
- [[MiniMax-M2.5]] (trained-model) — MiniMax's model, on Hugging Face as MiniMaxAI/MiniMax-M2.5.
- [[MiniMax-M2.7]] (trained-model) — MiniMax's model, on Hugging Face as MiniMaxAI/MiniMax-M2.7.
- [[MiniMax-M3]] (trained-model) — MiniMax's model, on Hugging Face as MiniMaxAI/MiniMax-M3.
- [[MiniMax-M3.1-Flash]] (trained-model) — MiniMax's model, on Hugging Face as MiniMaxAI/MiniMax-M3.1-Flash.

## Mistral AI

### Mistral 7B and Mixtral

- [[Mistral 7B]] (trained-model) — Mistral AI's model, on Hugging Face as mistralai/Mistral-7B-v0.1.
- [[Mixtral 8x7B]] (trained-model) — Mistral AI's model, on Hugging Face as mistralai/Mixtral-8x7B-v0.1.
- [[Mixtral 8x22B]] (trained-model) — Mistral AI's model, on Hugging Face as mistralai/Mixtral-8x22B-v0.1.
- [[Codestral 22B]] (trained-model) — Mistral AI's code model of May 2024.
- [[Mistral Medium 23.12]] (trained-model) — Mistral AI's closed model of December 2023, whose weights were not released.
- [[Mistral Large 24.02]] (trained-model) — Mistral AI's closed model of February 2024, whose weights were not released.
- [[Mistral Small 24.02]] (trained-model) — Mistral AI's closed model of February 2024, whose weights were not released.
- [[Mathstral]] (trained-model) — Mistral AI's model for mathematics, 2024.
- [[Codestral Mamba]] (trained-model) — Mistral AI's code model, on Hugging Face as mistralai/Mamba-Codestral-7B-v0.1.
- [[Mistral NeMo 12B]] (trained-model) — Mistral AI and NVIDIA's model of July 2024, on Hugging Face as mistralai/Mistral-Nemo-Base-2407.
- [[Mistral Large 2]] (trained-model) — Mistral AI's large dense model, 2024.
- [[Pixtral 12B]] (trained-model) — Mistral AI's model that reads images, 2024.
- [[Mistral Small 24.09]] (trained-model) — Mistral AI's model, on Hugging Face as mistralai/Mistral-Small-Instruct-2409.
- [[Ministral 8B]] (trained-model) — Mistral AI's small model of October 2024.
- [[Ministral 3B]] (trained-model) — Mistral AI's closed model of October 2024, whose weights were not released.
- [[Pixtral Large]] (trained-model) — Mistral AI's vision-language model, on Hugging Face as mistralai/Pixtral-Large-Instruct-2411.

### Mistral Small 3 and Magistral

- [[Codestral 25.01]] (trained-model) — Mistral AI's closed model of January 2025, whose weights were not released.
- [[Mistral Small 3]] (trained-model) — Mistral AI's model, on Hugging Face as mistralai/Mistral-Small-24B-Instruct-2501.
- [[Mistral Small 3.1]] (trained-model) — Mistral AI's model, on Hugging Face as mistralai/Mistral-Small-3.1-24B-Instruct-2503.
- [[Mistral Small 3.2]] (trained-model) — Mistral AI's model, on Hugging Face as mistralai/Mistral-Small-3.2-24B-Instruct-2506.
- [[Mistral Saba]] (trained-model) — Mistral AI's closed model of February 2025, whose weights were not released.
- [[Mistral Medium 3]] (trained-model) — Mistral AI's closed model of May 2025, whose weights were not released.
- [[Devstral]] (trained-model) — Mistral AI's model for software engineering agents, 2025.
- [[Magistral Small]] (trained-model) — Mistral AI's reasoning model of June 2025, trained with reinforcement learning.
- [[Magistral Medium]] (trained-model) — Mistral AI's closed model of June 2025, whose weights were not released.
- [[Devstral Medium]] (trained-model) — Mistral AI's closed model of July 2025, whose weights were not released.
- [[Mistral Medium 3.1]] (trained-model) — Mistral AI's closed model of August 2025, whose weights were not released.
- [[Ministral 3 3B]] (trained-model) — Mistral AI's model, on Hugging Face as mistralai/Ministral-3-3B-Instruct-2512.
- [[Ministral 3 8B]] (trained-model) — Mistral AI's model, on Hugging Face as mistralai/Ministral-3-8B-Instruct-2512.
- [[Ministral 3 14B]] (trained-model) — Mistral AI's model, on Hugging Face as mistralai/Ministral-3-14B-Instruct-2512.
- [[Devstral Small 2]] (trained-model) — Mistral AI's code model, on Hugging Face as mistralai/Devstral-Small-2-24B-Instruct-2512.
- [[Devstral 2]] (trained-model) — Mistral AI's code model, on Hugging Face as mistralai/Devstral-2-123B-Instruct-2512.
- [[Mistral Large 3]] (trained-model) — Mistral AI's model, on Hugging Face as mistralai/Mistral-Large-3-675B-Instruct-2512.

### Mistral Small 4 and later

- [[Mistral Small 4]] (trained-model) — Mistral AI's model, on Hugging Face as mistralai/Mistral-Small-4-119B-2603.
- [[Mistral Medium 3.5]] (trained-model) — Mistral AI's model, on Hugging Face as mistralai/Mistral-Medium-3.5-128B.
- [[Leanstral]] (trained-model) — Mistral AI's theorem-proving model, on Hugging Face as mistralai/Leanstral-2603.
- [[Mistral Large 4]] (trained-model) — Mistral AI's model, on Hugging Face as mistralai/Mistral-Large-4-1T-A52B.

## Moonshot AI

### Kimi

- [[Moonlight-16B-A3B]] (trained-model) — Moonshot AI's model, on Hugging Face as moonshotai/Moonlight-16B-A3B.
- [[Kimi-VL-A3B]] (trained-model) — Moonshot AI's vision-language model, on Hugging Face as moonshotai/Kimi-VL-A3B-Thinking.
- [[Kimi-Dev-72B]] (trained-model) — Moonshot AI's code model, on Hugging Face as moonshotai/Kimi-Dev-72B.
- [[Kimi K2]] (trained-model) — Moonshot AI's model, on Hugging Face as moonshotai/Kimi-K2-Instruct.
- [[Kimi Linear 48B-A3B]] (trained-model) — Moonshot AI's model, on Hugging Face as moonshotai/Kimi-Linear-48B-A3B-Instruct.
- [[Kimi K2.5]] (trained-model) — Moonshot AI's model, on Hugging Face as moonshotai/Kimi-K2.5.
- [[Kimi K2.6]] (trained-model) — Moonshot AI's model, on Hugging Face as moonshotai/Kimi-K2.6.
- [[Kimi K2.7 Code]] (trained-model) — Moonshot AI's code model, on Hugging Face as moonshotai/Kimi-K2.7-Code.
- [[Kimi K3]] (trained-model) — Moonshot AI's model, on Hugging Face as moonshotai/Kimi-K3.
- [[Kimi K3.1 Pro]] (trained-model) — Moonshot AI's model, on Hugging Face as moonshotai/Kimi-K3.1-Pro.

### Closed Kimi models

- [[Moonshot-v1]] (trained-model) — Moonshot AI's closed model, whose weights were not released.
- [[Kimi k1.5]] (trained-model) — Moonshot AI's closed model of January 2025, whose weights were not released.

## NAVER

### HyperCLOVA X

- [[HyperCLOVA X SEED Think 32B]] (trained-model) — NAVER's reasoning model, on Hugging Face as naver-hyperclovax/HyperCLOVAX-SEED-Think-32B.

## NVIDIA

### Nemotron

- [[Nemotron-3 8B]] (trained-model) — NVIDIA's model, on Hugging Face as nvidia/nemotron-3-8b-base-4k.
- [[Nemotron-4 340B]] (trained-model) — NVIDIA's model, on Hugging Face as nvidia/Nemotron-4-340B-Base.
- [[Nemotron-Mini-4B]] (trained-model) — NVIDIA's model, on Hugging Face as nvidia/Nemotron-Mini-4B-Instruct.
- [[Hymba-1.5B]] (trained-model) — NVIDIA's model, on Hugging Face as nvidia/Hymba-1.5B-Instruct.
- [[NVLM-D-72B]] (trained-model) — NVIDIA's vision-language model, on Hugging Face as nvidia/NVLM-D-72B.
- [[Nemotron-H-8B]] (trained-model) — NVIDIA's model, on Hugging Face as nvidia/Nemotron-H-8B-Base-8K.
- [[Nemotron-H-47B]] (trained-model) — NVIDIA's model, on Hugging Face as nvidia/Nemotron-H-47B-Base-8K.
- [[Nemotron-H-56B]] (trained-model) — NVIDIA's hybrid of Mamba-2 and attention layers, of April 2025.
- [[Nemotron Nano 9B v2]] (trained-model) — NVIDIA's model, on Hugging Face as nvidia/NVIDIA-Nemotron-Nano-9B-v2.
- [[Nemotron Nano 12B v2]] (trained-model) — NVIDIA's model, on Hugging Face as nvidia/NVIDIA-Nemotron-Nano-12B-v2.
- [[Nemotron 3 Nano 4B]] (trained-model) — NVIDIA's model, on Hugging Face as nvidia/NVIDIA-Nemotron-3-Nano-4B-BF16.
- [[Nemotron 3 Nano 30B-A3B]] (trained-model) — NVIDIA's model, on Hugging Face as nvidia/NVIDIA-Nemotron-3-Nano-30B-A3B-BF16.
- [[Nemotron 3 Super 120B-A12B]] (trained-model) — NVIDIA's model, on Hugging Face as nvidia/NVIDIA-Nemotron-3-Super-120B-A12B-BF16.
- [[Nemotron 3 Ultra 550B-A55B]] (trained-model) — NVIDIA's model, on Hugging Face as nvidia/NVIDIA-Nemotron-3-Ultra-550B-A55B-BF16.
- [[Nemotron 3.5 Lightning 30B-A3B]] (trained-model) — NVIDIA's model, on Hugging Face as nvidia/NVIDIA-Nemotron-3.5-Lightning-30B-A3B-BF16.
- [[Nemotron 3.5 Bolt 74B-A9B]] (trained-model) — NVIDIA's model, on Hugging Face as nvidia/NVIDIA-Nemotron-3.5-Bolt-74B-A9B-24GB.

### Llama Nemotron

- [[Llama-3.1-Nemotron-70B]] (trained-model) — NVIDIA's model, on Hugging Face as nvidia/Llama-3.1-Nemotron-70B-Instruct-HF.
- [[Llama-3.1-Nemotron-Nano-8B]] (trained-model) — NVIDIA's reasoning model, on Hugging Face as nvidia/Llama-3.1-Nemotron-Nano-8B-v1.
- [[Llama-3.3-Nemotron-Super-49B]] (trained-model) — NVIDIA's reasoning model, on Hugging Face as nvidia/Llama-3_3-Nemotron-Super-49B-v1_5.
- [[Llama-3.1-Nemotron-Ultra-253B]] (trained-model) — NVIDIA's reasoning model, on Hugging Face as nvidia/Llama-3_1-Nemotron-Ultra-253B-v1.

## OpenAI

### GPT-1 to GPT-3

- [[GPT-1]] (trained-model) — OpenAI's generatively pretrained transformer of 2018, the first of the series.
- [[GPT-2]] (trained-model) — OpenAI's model, on Hugging Face as openai-community/gpt2-xl.
- [[GPT-3]] (trained-model) — OpenAI's 175-billion-parameter model of 2020, with weights not released.
- [[Codex]] (trained-model) — OpenAI's GPT model fine-tuned on code, 2021.
- [[InstructGPT]] (trained-model) — OpenAI's GPT-3 fine-tuned to follow instructions with human feedback, 2022.

### GPT-3.5 and GPT-4

- [[GPT-3.5 Turbo]] (trained-model) — OpenAI's model behind ChatGPT in 2023.
- [[GPT-4]] (trained-model) — OpenAI's model of March 2023, with a technical report and weights not released.
- [[GPT-4 Turbo]] (trained-model) — OpenAI's model of November 2023 with a context of 128 thousand tokens.
- [[GPT-4o]] (trained-model) — OpenAI's natively multimodal model of May 2024.
- [[GPT-4o mini]] (trained-model) — OpenAI's closed model of July 2024, whose weights were not released.
- [[GPT-4.5]] (trained-model) — OpenAI's model of February 2025.
- [[GPT-4.1]] (trained-model) — OpenAI's model of April 2025 with a context of a million tokens.
- [[GPT-4.1 mini]] (trained-model) — OpenAI's closed model of April 2025, whose weights were not released.
- [[GPT-4.1 nano]] (trained-model) — OpenAI's closed model of April 2025, whose weights were not released.

### Reasoning models

- [[OpenAI o1]] (trained-model) — OpenAI's first reasoning model, trained with reinforcement learning to think before it answers.
- [[o1-mini]] (trained-model) — the small o1 model, 2024.
- [[o3-mini]] (trained-model) — the small o3 model, 2025.
- [[o1-pro]] (trained-model) — OpenAI's closed model of March 2025, whose weights were not released.
- [[OpenAI o3]] (trained-model) — OpenAI's reasoning model that followed o1.
- [[OpenAI o4-mini]] (trained-model) — OpenAI's small reasoning model of April 2025.
- [[codex-1]] (trained-model) — OpenAI's closed model of May 2025, whose weights were not released.
- [[o3-pro]] (trained-model) — OpenAI's closed model of June 2025, whose weights were not released.

### GPT-5

- [[GPT-5]] (trained-model) — OpenAI's model of August 2025, with its system card.
- [[GPT-5 mini]] (trained-model) — OpenAI's closed model of August 2025, whose weights were not released.
- [[GPT-5 nano]] (trained-model) — OpenAI's closed model of August 2025, whose weights were not released.
- [[GPT-5-Codex]] (trained-model) — OpenAI's closed model of September 2025, whose weights were not released.
- [[GPT-5 pro]] (trained-model) — OpenAI's closed model of October 2025, whose weights were not released.
- [[GPT-5-Codex-Mini]] (trained-model) — OpenAI's closed model of November 2025, whose weights were not released.
- [[GPT-5.1]] (trained-model) — OpenAI's closed model of November 2025, whose weights were not released.
- [[GPT-5.1-Codex]] (trained-model) — OpenAI's closed model of November 2025, whose weights were not released.
- [[GPT-5.1-Codex-Mini]] (trained-model) — OpenAI's closed model of November 2025, whose weights were not released.
- [[GPT-5.1-Codex-Max]] (trained-model) — OpenAI's closed model of November 2025, whose weights were not released.
- [[GPT-5.2]] (trained-model) — OpenAI's closed model of December 2025, whose weights were not released.
- [[GPT-5.2 Pro]] (trained-model) — OpenAI's closed model of December 2025, whose weights were not released.
- [[GPT-5.2-Codex]] (trained-model) — OpenAI's closed model of December 2025, whose weights were not released.
- [[GPT-5.3-Codex]] (trained-model) — OpenAI's closed model of February 2026, whose weights were not released.
- [[GPT-5.3-Codex-Spark]] (trained-model) — OpenAI's closed model of February 2026, whose weights were not released.
- [[GPT-5.3 Instant]] (trained-model) — OpenAI's closed model of March 2026, whose weights were not released.
- [[GPT-5.4]] (trained-model) — OpenAI's closed model of March 2026, whose weights were not released.
- [[GPT-5.4 Pro]] (trained-model) — OpenAI's closed model of March 2026, whose weights were not released.
- [[GPT-5.4 mini]] (trained-model) — OpenAI's closed model of March 2026, whose weights were not released.
- [[GPT-5.4 nano]] (trained-model) — OpenAI's closed model of March 2026, whose weights were not released.
- [[GPT-5.5]] (trained-model) — OpenAI's closed model of April 2026, whose weights were not released.
- [[GPT-5.5 Pro]] (trained-model) — OpenAI's closed model of April 2026, whose weights were not released.
- [[GPT-5.6 Sol]] (trained-model) — OpenAI's closed model of July 2026, whose weights were not released.
- [[GPT-5.6 Terra]] (trained-model) — OpenAI's closed model of July 2026, whose weights were not released.
- [[GPT-5.6 Luna]] (trained-model) — OpenAI's closed model of July 2026, whose weights were not released.

### GPT-6

- [[GPT-6 Astra]] (trained-model) — OpenAI's closed model of September 2026, whose weights were not released.
- [[GPT-6 Sol]] (trained-model) — OpenAI's closed model of September 2026, whose weights were not released.
- [[GPT-6 Luna]] (trained-model) — OpenAI's closed model of September 2026, whose weights were not released.
- [[GPT-6.1 Sol]] (trained-model) — OpenAI's closed model of September 2026, whose weights were not released.
- [[GPT-6.1 Terra]] (trained-model) — OpenAI's closed model of October 2026, whose weights were not released.
- [[GPT-6.2 Astra]] (trained-model) — OpenAI's closed model of November 2026, whose weights were not released.
- [[GPT-6.2 Sol]] (trained-model) — OpenAI's closed model of November 2026, whose weights were not released.
- [[GPT-6.3 Astra]] (trained-model) — OpenAI's closed model of December 2026, whose weights were not released.

### Open-weight models

- [[gpt-oss-20b]] (trained-model) — OpenAI's model, on Hugging Face as openai/gpt-oss-20b.
- [[gpt-oss-120b]] (trained-model) — OpenAI's model, on Hugging Face as openai/gpt-oss-120b.

## OpenBMB (ModelBest and Tsinghua)

### MiniCPM

- [[MiniCPM-2B]] (trained-model) — OpenBMB's small model of 2024, the paper that introduced the warmup-stable-decay schedule.
- [[MiniCPM3-4B]] (trained-model) — OpenBMB's model, on Hugging Face as openbmb/MiniCPM3-4B.
- [[MiniCPM4-8B]] (trained-model) — OpenBMB's model, on Hugging Face as openbmb/MiniCPM4-8B.
- [[MiniCPM5-1B]] (trained-model) — OpenBMB's model, on Hugging Face as openbmb/MiniCPM5-1B.
- [[MiniCPM5-2B]] (trained-model) — OpenBMB's model, on Hugging Face as openbmb/MiniCPM5-2B.
- [[MiniCPM5-15B-A2.5B]] (trained-model) — OpenBMB's model, on Hugging Face as openbmb/MiniCPM5-15B-A2.5B.
- [[MiniCPM-V 2.6]] (trained-model) — OpenBMB's vision-language model, on Hugging Face as openbmb/MiniCPM-V-2_6.
- [[MiniCPM-V 4.5]] (trained-model) — OpenBMB's vision-language model, on Hugging Face as openbmb/MiniCPM-V-4_5.
- [[MiniCPM-o 2.6]] (trained-model) — OpenBMB's model that reads text, images, audio and video, on Hugging Face as openbmb/MiniCPM-o-2_6.

## Prime Intellect

### INTELLECT

- [[INTELLECT-3]] (trained-model) — Prime Intellect's model, on Hugging Face as PrimeIntellect/INTELLECT-3.

## rednote

### dots

- [[dots.llm1]] (trained-model) — rednote's mixture-of-experts model of June 2025.

## Reka

### Reka

- [[Reka Flash]] (trained-model) — Reka's closed model of February 2024, whose weights were not released.
- [[Reka Edge]] (trained-model) — Reka's closed model of February 2024, whose weights were not released.
- [[Reka Core]] (trained-model) — Reka's closed model of April 2024, whose weights were not released.
- [[Reka Flash 3]] (trained-model) — Reka's reasoning model, on Hugging Face as RekaAI/reka-flash-3.
- [[Reka Flash 3.1]] (trained-model) — Reka's reasoning model, on Hugging Face as RekaAI/reka-flash-3.1.
- [[Reka Edge 2603]] (trained-model) — Reka's vision-language model, on Hugging Face as RekaAI/reka-edge-2603.

## Salesforce

### BLIP and XGen

- [[BLIP-2]] (trained-model) — Salesforce's model that connects a frozen image encoder to a frozen language model through a querying transformer, on Hugging Face as Salesforce/blip2-opt-2.7b.
- [[XGen-7B]] (trained-model) — Salesforce's model, on Hugging Face as Salesforce/xgen-7b-8k-base.

## Sarvam AI

### Sarvam

- [[Sarvam-M]] (trained-model) — Sarvam AI's model, on Hugging Face as sarvamai/sarvam-m.
- [[Sarvam 105B]] (trained-model) — Sarvam AI's model, on Hugging Face as sarvamai/sarvam-105b.

## ServiceNow

### Apriel

- [[Apriel-1.5-15B-Thinker]] (trained-model) — ServiceNow's reasoning model, on Hugging Face as ServiceNow-AI/Apriel-1.5-15b-Thinker.

## Shanghai AI Laboratory

### InternLM and Intern-S

- [[InternLM 7B]] (trained-model) — Shanghai AI Laboratory's model, on Hugging Face as internlm/internlm-7b.
- [[InternLM 20B]] (trained-model) — Shanghai AI Laboratory's model, on Hugging Face as internlm/internlm-20b.
- [[InternLM2 7B]] (trained-model) — Shanghai AI Laboratory's model, on Hugging Face as internlm/internlm2-chat-7b.
- [[InternLM2 20B]] (trained-model) — Shanghai AI Laboratory's model of January 2024.
- [[InternLM2.5 7B]] (trained-model) — Shanghai AI Laboratory's model, on Hugging Face as internlm/internlm2_5-7b-chat.
- [[InternLM2.5 20B]] (trained-model) — Shanghai AI Laboratory's model, on Hugging Face as internlm/internlm2_5-20b-chat.
- [[InternLM3 8B]] (trained-model) — Shanghai AI Laboratory's model, on Hugging Face as internlm/internlm3-8b-instruct.
- [[Intern-S1-mini]] (trained-model) — Shanghai AI Laboratory's multimodal reasoning model, on Hugging Face as internlm/Intern-S1-mini.
- [[Intern-S1]] (trained-model) — Shanghai AI Laboratory's multimodal reasoning model, on Hugging Face as internlm/Intern-S1.
- [[Intern-S1-Pro]] (trained-model) — Shanghai AI Laboratory's multimodal reasoning model, on Hugging Face as internlm/Intern-S1-Pro.
- [[Intern-S2]] (trained-model) — Shanghai AI Laboratory's multimodal reasoning model, on Hugging Face as internlm/Intern-S2-397B.

### InternVL

- [[InternVL2-8B]] (trained-model) — Shanghai AI Laboratory's vision-language model, on Hugging Face as OpenGVLab/InternVL2-8B.
- [[InternVL2.5-8B]] (trained-model) — Shanghai AI Laboratory's vision-language model, on Hugging Face as OpenGVLab/InternVL2_5-8B.
- [[InternVL2.5 78B]] (trained-model) — Shanghai AI Laboratory's open vision-language model, on Hugging Face as OpenGVLab/InternVL2_5-78B.
- [[InternVL3-8B]] (trained-model) — Shanghai AI Laboratory's vision-language model, on Hugging Face as OpenGVLab/InternVL3-8B.
- [[InternVL3-78B]] (trained-model) — Shanghai AI Laboratory's vision-language model, on Hugging Face as OpenGVLab/InternVL3-78B.
- [[InternVL3.5-8B]] (trained-model) — Shanghai AI Laboratory's vision-language model, on Hugging Face as OpenGVLab/InternVL3_5-8B.
- [[InternVL3.5-241B-A28B]] (trained-model) — Shanghai AI Laboratory's vision-language model, on Hugging Face as OpenGVLab/InternVL3_5-241B-A28B.

## Singapore University of Technology and Design

### TinyLlama

- [[TinyLlama]] (trained-model) — a 1.1-billion-parameter model of 2024 trained on about three trillion tokens.

## Skywork

### Skywork

- [[Skywork-R1V2-38B]] (trained-model) — Skywork's vision-language reasoning model, on Hugging Face as Skywork/Skywork-R1V2-38B.

## Snowflake

### Arctic

- [[Snowflake Arctic]] (trained-model) — Snowflake's dense-and-mixture-of-experts hybrid model of April 2024.

## Stability AI

### StableLM

- [[StableLM 2 12B]] (trained-model) — Stability AI's model, on Hugging Face as stabilityai/stablelm-2-12b.

## Stanford University

### Alpaca

- [[Alpaca 7B]] (trained-model) — Stanford's LLaMA fine-tuned on instructions generated by a larger model, 2023.

## StepFun

### Step

- [[Step3]] (trained-model) — StepFun's vision-language model, on Hugging Face as stepfun-ai/step3.
- [[Step-3.5-Flash]] (trained-model) — StepFun's model, on Hugging Face as stepfun-ai/Step-3.5-Flash.
- [[Step-3.7-Flash]] (trained-model) — StepFun's model, on Hugging Face as stepfun-ai/Step-3.7-Flash.
- [[Step3-VL-10B]] (trained-model) — StepFun's vision-language model, on Hugging Face as stepfun-ai/Step3-VL-10B.

## Swiss AI Initiative

### Apertus

- [[Apertus 8B]] (trained-model) — the Swiss AI Initiative's model, on Hugging Face as swiss-ai/Apertus-8B-Instruct-2509.
- [[Apertus 70B]] (trained-model) — the Swiss AI Initiative's model, on Hugging Face as swiss-ai/Apertus-70B-2509.

## Technology Innovation Institute

### Falcon

- [[Falcon 7B]] (trained-model) — the Technology Innovation Institute's model, on Hugging Face as tiiuae/falcon-7b.
- [[Falcon 40B]] (trained-model) — TII's model of May 2023, on Hugging Face as tiiuae/falcon-40b.
- [[Falcon 180B]] (trained-model) — TII's model of September 2023, on Hugging Face as tiiuae/falcon-180B.
- [[Falcon 2 11B]] (trained-model) — the Technology Innovation Institute's model, on Hugging Face as tiiuae/falcon-11B.
- [[Falcon Mamba 7B]] (trained-model) — the Technology Innovation Institute's attention-free Mamba model, 2024.
- [[Falcon3-1B]] (trained-model) — the Technology Innovation Institute's model, on Hugging Face as tiiuae/Falcon3-1B-Instruct.
- [[Falcon3-3B]] (trained-model) — the Technology Innovation Institute's model, on Hugging Face as tiiuae/Falcon3-3B-Instruct.
- [[Falcon3-7B]] (trained-model) — the Technology Innovation Institute's model, on Hugging Face as tiiuae/Falcon3-7B-Instruct.
- [[Falcon3-10B]] (trained-model) — the Technology Innovation Institute's model, on Hugging Face as tiiuae/Falcon3-10B-Instruct.
- [[Falcon3-Mamba-7B]] (trained-model) — the Technology Innovation Institute's model, on Hugging Face as tiiuae/Falcon3-Mamba-7B-Instruct.
- [[Falcon-H1-0.5B]] (trained-model) — the Technology Innovation Institute's model, on Hugging Face as tiiuae/Falcon-H1-0.5B-Instruct.
- [[Falcon-H1-1.5B]] (trained-model) — the Technology Innovation Institute's model, on Hugging Face as tiiuae/Falcon-H1-1.5B-Instruct.
- [[Falcon-H1-3B]] (trained-model) — the Technology Innovation Institute's model, on Hugging Face as tiiuae/Falcon-H1-3B-Instruct.
- [[Falcon-H1-7B]] (trained-model) — the Technology Innovation Institute's model, on Hugging Face as tiiuae/Falcon-H1-7B-Instruct.
- [[Falcon-H1-34B]] (trained-model) — the Technology Innovation Institute's model, on Hugging Face as tiiuae/Falcon-H1-34B-Instruct.
- [[Falcon-H1R-7B]] (trained-model) — the Technology Innovation Institute's reasoning model, on Hugging Face as tiiuae/Falcon-H1R-7B.

## Tencent

### Closed Hunyuan models

- [[Hunyuan Pro]] (trained-model) — Tencent's closed model of September 2023, whose weights were not released.
- [[Hunyuan Standard]] (trained-model) — Tencent's closed model of November 2023, whose weights were not released.
- [[Hunyuan Lite]] (trained-model) — Tencent's closed model of April 2024, whose weights were not released.
- [[Hunyuan Vision]] (trained-model) — Tencent's closed model of July 2024, whose weights were not released.
- [[Hunyuan Code]] (trained-model) — Tencent's closed model of July 2024, whose weights were not released.
- [[Hunyuan Turbo]] (trained-model) — Tencent's closed model of September 2024, whose weights were not released.
- [[Hunyuan Turbo Vision]] (trained-model) — Tencent's closed model of November 2024, whose weights were not released.
- [[Hunyuan Lite Vision]] (trained-model) — Tencent's closed model of December 2024, whose weights were not released.
- [[Hunyuan Standard Vision]] (trained-model) — Tencent's closed model of December 2024, whose weights were not released.
- [[Hunyuan TurboS]] (trained-model) — Tencent's closed model of February 2025, whose weights were not released.
- [[Hunyuan T1]] (trained-model) — Tencent's closed model of March 2025, whose weights were not released.
- [[Hunyuan TurboS Vision]] (trained-model) — Tencent's closed model of April 2025, whose weights were not released.
- [[Hunyuan T1 Vision]] (trained-model) — Tencent's closed model of May 2025, whose weights were not released.
- [[Hunyuan Large Vision]] (trained-model) — Tencent's closed model of May 2025, whose weights were not released.
- [[HY 2.0]] (trained-model) — Tencent's closed model of November 2025, whose weights were not released.
- [[HY Vision 1.5]] (trained-model) — Tencent's closed model of December 2025, whose weights were not released.

### Open-weight Hunyuan models

- [[Hunyuan-Large]] (trained-model) — Tencent's model, on Hugging Face as tencent/Tencent-Hunyuan-Large.
- [[Hunyuan-0.5B]] (trained-model) — Tencent's model, on Hugging Face as tencent/Hunyuan-0.5B-Instruct.
- [[Hunyuan-1.8B]] (trained-model) — Tencent's model, on Hugging Face as tencent/Hunyuan-1.8B-Instruct.
- [[Hunyuan-4B]] (trained-model) — Tencent's model, on Hugging Face as tencent/Hunyuan-4B-Instruct.
- [[Hunyuan-7B]] (trained-model) — Tencent's model, on Hugging Face as tencent/Hunyuan-7B-Instruct.
- [[Hunyuan-A13B]] (trained-model) — Tencent's model, on Hugging Face as tencent/Hunyuan-A13B-Instruct.
- [[Hy3]] (trained-model) — Tencent's model, on Hugging Face as tencent/Hy3.
- [[Hy4]] (trained-model) — Tencent's model, on Hugging Face as tencent/Hy4.
- [[Hy4-flash]] (trained-model) — Tencent's model, on Hugging Face as tencent/Hy4-flash.

## University of Wisconsin-Madison and Microsoft

### LLaVA

- [[LLaVA-1.5 13B]] (trained-model) — the visual instruction-tuned model of Liu and colleagues, a CLIP image encoder joined to a language model by a learned projection, on Hugging Face as liuhaotian/llava-v1.5-13b.

## Upstage

### Solar

- [[SOLAR 10.7B]] (trained-model) — Upstage's model, on Hugging Face as upstage/SOLAR-10.7B-Instruct-v1.0.
- [[Solar Open 100B]] (trained-model) — Upstage's model, on Hugging Face as upstage/Solar-Open-100B.
- [[Solar Open2 250B]] (trained-model) — Upstage's model, on Hugging Face as upstage/Solar-Open2-250B.

## xAI

### Grok

- [[Grok-1]] (trained-model) — xAI's model, on Hugging Face as xai-org/grok-1.
- [[Grok-1.5]] (trained-model) — xAI's closed model of March 2024, whose weights were not released.
- [[Grok-2]] (trained-model) — xAI's model, on Hugging Face as xai-org/grok-2.
- [[Grok-2 mini]] (trained-model) — xAI's closed model of August 2024, whose weights were not released.
- [[Grok 3]] (trained-model) — xAI's model of February 2025.
- [[Grok 3 mini]] (trained-model) — xAI's closed model of February 2025, whose weights were not released.
- [[Grok 4]] (trained-model) — xAI's model of July 2025.
- [[Grok Code Fast 1]] (trained-model) — xAI's closed model of August 2025, whose weights were not released.
- [[Grok 4 Fast]] (trained-model) — xAI's closed model of September 2025, whose weights were not released.
- [[Grok 4.1]] (trained-model) — xAI's closed model of November 2025, whose weights were not released.
- [[Grok 4.1 Fast]] (trained-model) — xAI's closed model of November 2025, whose weights were not released.
- [[Grok 4.20]] (trained-model) — xAI's closed model of March 2026, whose weights were not released.
- [[Grok 4.3]] (trained-model) — xAI's closed model, whose weights were not released.
- [[Grok Build 0.1]] (trained-model) — xAI's closed model of May 2026, whose weights were not released.
- [[Grok 4.5]] (trained-model) — xAI's closed model of July 2026, whose weights were not released.
- [[Grok 4.6]] (trained-model) — xAI's closed model of August 2026, whose weights were not released.
- [[Grok 4.7]] (trained-model) — xAI's closed model of September 2026, whose weights were not released.

## Xiaomi

### MiMo

- [[MiMo-7B]] (trained-model) — Xiaomi's model, on Hugging Face as XiaomiMiMo/MiMo-7B-RL.
- [[MiMo-VL-7B]] (trained-model) — Xiaomi's vision-language model, on Hugging Face as XiaomiMiMo/MiMo-VL-7B-RL.
- [[MiMo-V2-Flash]] (trained-model) — Xiaomi's model, on Hugging Face as XiaomiMiMo/MiMo-V2-Flash.
- [[MiMo-V2.5]] (trained-model) — Xiaomi's model, on Hugging Face as XiaomiMiMo/MiMo-V2.5.
- [[MiMo-V2.5-Pro]] (trained-model) — Xiaomi's model, on Hugging Face as XiaomiMiMo/MiMo-V2.5-Pro.
- [[MiMo-V2.6-Flash]] (trained-model) — Xiaomi's model, on Hugging Face as XiaomiMiMo/MiMo-V2.6-Flash-RL.
- [[MiMo-V2.6-Pro]] (trained-model) — Xiaomi's model, on Hugging Face as XiaomiMiMo/MiMo-V2.6-Pro-RL.

## Zhipu AI (Z.ai)

### GLM before GLM-4

- [[GLM-130B]] (trained-model) — Tsinghua and Zhipu's bilingual 130-billion-parameter model of 2022.
- [[ChatGLM]] (trained-model) — Zhipu AI's closed model of March 2023, whose weights were not released.
- [[ChatGLM-6B]] (trained-model) — Zhipu AI and Tsinghua University's bilingual chat model, 2023.
- [[ChatGLM2-6B]] (trained-model) — Zhipu AI's model, on Hugging Face as zai-org/chatglm2-6b.
- [[ChatGLM3-6B]] (trained-model) — Zhipu AI's model, on Hugging Face as zai-org/chatglm3-6b.
- [[CodeGeeX2-6B]] (trained-model) — Zhipu AI's code model, on Hugging Face as zai-org/codegeex2-6b.

### GLM-4

- [[GLM-4-9B]] (trained-model) — Zhipu's open model of June 2024.
- [[GLM-4V-9B]] (trained-model) — Zhipu AI's vision-language model, on Hugging Face as zai-org/glm-4v-9b.
- [[CodeGeeX4-9B]] (trained-model) — Zhipu AI's code model, on Hugging Face as zai-org/codegeex4-all-9b.
- [[GLM-4-32B]] (trained-model) — Zhipu AI's model, on Hugging Face as zai-org/GLM-4-32B-0414.
- [[GLM-Z1-9B]] (trained-model) — Zhipu AI's reasoning model, on Hugging Face as zai-org/GLM-Z1-9B-0414.
- [[GLM-Z1-32B]] (trained-model) — Zhipu AI's reasoning model, on Hugging Face as zai-org/GLM-Z1-32B-0414.
- [[GLM-4.1V-9B-Thinking]] (trained-model) — Zhipu AI's vision-language reasoning model, on Hugging Face as zai-org/GLM-4.1V-9B-Thinking.
- [[GLM-4.5-Air]] (trained-model) — Zhipu AI's model, on Hugging Face as zai-org/GLM-4.5-Air.
- [[GLM-4.5]] (trained-model) — Zhipu AI's model, on Hugging Face as zai-org/GLM-4.5.
- [[GLM-4.5V]] (trained-model) — Zhipu AI's vision-language model, on Hugging Face as zai-org/GLM-4.5V.
- [[GLM-4.6]] (trained-model) — Zhipu AI's model, on Hugging Face as zai-org/GLM-4.6.
- [[GLM-4.6V]] (trained-model) — Zhipu AI's vision-language model, on Hugging Face as zai-org/GLM-4.6V.
- [[GLM-4.6V-Flash]] (trained-model) — Zhipu AI's vision-language model, on Hugging Face as zai-org/GLM-4.6V-Flash.
- [[GLM-4.7]] (trained-model) — Zhipu AI's model, on Hugging Face as zai-org/GLM-4.7.
- [[GLM-4.7-Flash]] (trained-model) — Zhipu AI's model, on Hugging Face as zai-org/GLM-4.7-Flash.

### GLM-5

- [[GLM-5]] (trained-model) — Zhipu AI's model, on Hugging Face as zai-org/GLM-5.
- [[GLM-5.1]] (trained-model) — Zhipu AI's model, on Hugging Face as zai-org/GLM-5.1.
- [[GLM-5.2]] (trained-model) — Zhipu AI's model, on Hugging Face as zai-org/GLM-5.2.
- [[GLM-5.3]] (trained-model) — Zhipu AI's model, on Hugging Face as zai-org/GLM-5.3.
- [[GLM-5.3-Flash]] (trained-model) — Zhipu AI's model, on Hugging Face as zai-org/GLM-5.3-Flash.

### Closed GLM models

- [[GLM-4]] (trained-model) — Zhipu AI's closed model of January 2024, whose weights were not released.
- [[GLM-4-Air]] (trained-model) — Zhipu AI's closed model of June 2024, whose weights were not released.
- [[GLM-4-Flash]] (trained-model) — Zhipu AI's closed model of June 2024, whose weights were not released.
- [[GLM-4-Plus]] (trained-model) — Zhipu AI's closed model of August 2024, whose weights were not released.
- [[GLM-Zero-Preview]] (trained-model) — Zhipu AI's closed model of December 2024, whose weights were not released.
- [[GLM-5-Turbo]] (trained-model) — Zhipu AI's closed model of March 2026, whose weights were not released.
- [[GLM-5V-Turbo]] (trained-model) — Zhipu AI's closed model of April 2026, whose weights were not released.
- [[GLM-5.4]] (trained-model) — Zhipu AI's closed model of November 2026, whose weights were not released.

## Zyphra

### Zamba and ZAYA

- [[Zamba2-7B]] (trained-model) — Zyphra's hybrid of Mamba-2 and shared attention blocks, of October 2024.
- [[ZAYA1-8B]] (trained-model) — Zyphra's model, on Hugging Face as Zyphra/ZAYA1-8B.
