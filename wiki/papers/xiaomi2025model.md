---
type: paper
title: "Model card of MiMo-7B-RL"
authors: [Xiaomi MiMo]
year: 2025
venue: "Hugging Face model card"
url: "https://huggingface.co/XiaomiMiMo/MiMo-7B-RL"
summary: "The model card of the released MiMo-7B-RL weights, with the licence, the model size, the links to the technical report and the other checkpoints, and the evaluation results."
review: draft
---

## What it shows

- The released weights are on Hugging Face as XiaomiMiMo/MiMo-7B-RL under the MIT licence, and the card links the technical report at arXiv:2505.07608 and the base, SFT and RL-Zero checkpoints.
- The card displays a model size of 8 billion parameters and lists the evaluation results of MiMo-7B-RL on mathematics, code, STEM and general benchmarks.
- The card dates the technical report 12 May 2025 and records the 30 May 2025 update that scaled the SFT data to 6M instances and extended the RL generation budget, producing MiMo-7B-RL-0530.

## Limits

- The card gives no architecture or training hyperparameters; those are in the technical report and in the configuration file of the released weights.
- The card's model size is rounded to 8 billion; the exact count of the released tensors is 7,833,409,536, as the safetensors index of the repository records.
