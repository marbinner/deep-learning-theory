---
type: paper
title: "LLM Pruning and Distillation in Practice: The Minitron Approach"
authors:
  - Sharath Turuvekere Sreenivas
  - Saurav Muralidharan
  - Raviraj Joshi
  - Marcin Chochowski
  - Ameya Sunil Mahabaleshwarkar
  - Gerald Shen
  - Jiaqi Zeng
  - Zijia Chen
  - Yoshi Suhara
  - Shizhe Diao
  - Chenhan Yu
  - Wei-Chun Chen
  - Hayley Ross
  - Oluwatobi Olabiyi
  - Ashwath Aithal
  - Oleksii Kuchaiev
  - Daniel Korzekwa
  - Pavlo Molchanov
  - Mostofa Patwary
  - Mohammad Shoeybi
  - Jan Kautz
  - Bryan Catanzaro
year: 2024
venue: "arXiv preprint"
arxiv: "2408.11796"
summary: "NVIDIA's report on compressing Mistral NeMo 12B to 8B and Llama 3.1 8B to 4B by structured pruning and distillation, with a teacher-correction phase for when the pretraining data is unavailable."
review: draft
---

## What it shows

- The report compresses Llama 3.1 8B and Mistral NeMo 12B to 4B and 8B parameters by structured pruning and knowledge distillation, adding a teacher-correction phase that adapts the unpruned model to the distillation dataset when the original pretraining data is restricted (Abstract; Sections 1 and 2).
- Teacher correction is a lightweight fine-tuning of the teacher on the distillation dataset with about 100B tokens, 120 warm-up steps and one-fifth of the peak learning rate, and it improves the guidance that the teacher gives the student (Sections 2.1 and 3.2).
- Pruning ranks heads, neurons and embedding channels by activation-based importance on a calibration set of 1024 samples, and layers by the effect of removing a contiguous group of them on the validation loss and on Winogrande accuracy; the student is retrained by logit-only distillation with a forward Kullback-Leibler loss (Sections 2.2 and 2.3).
- The starting model Mistral NeMo 12B has a hidden dimension of 5120 and an MLP hidden dimension of 14336; the 8B student keeps the depth and the attention heads and reduces the hidden dimension to 4096 and the MLP width to 11520 (Section 3.3).
- Mistral NeMo 12B and Llama 3.1 8B are pretrained on proprietary datasets that the authors do not have access to; the report starts from the base weights that are openly available on Hugging Face (Section 3.1).
- The distillation retraining uses 380B tokens, which the report puts as up to 40 times fewer than the 15T tokens of the pretraining of Llama 3.1 8B (Section 4).

## Limits

- The report gives the architecture of Mistral NeMo 12B as the two widths of its starting model and, through Table 3 and the statements that the depth and the attention heads are unchanged, its 40 layers and 32 query heads; Table 3 gives a head dimension of 128 and a vocabulary of 131072 for the compressed model. It gives no context length of the original model and no training recipe.
- It gives no number of pretraining tokens of Mistral NeMo 12B and no description of its pretraining data beyond calling it proprietary.
- Its accuracy numbers are its own evaluations, except the entries it marks as taken from the corresponding papers; the compressed models are its subject, and Mistral NeMo 12B also appears in Table 1 as an evaluated baseline (12B-Base and 12B-FT) beside them.
