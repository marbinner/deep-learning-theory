---
type: paper
title: "BLOOMZ model card"
authors: [BigScience Workshop]
year: 2022
venue: "Hugging Face model card"
url: https://huggingface.co/bigscience/bloomz
summary: The model card of BLOOMZ, with the released checkpoint's licence, its finetuning on xP3, its architecture following BLOOM, its finetuning steps, tokens and precision, and its citation.
review: draft
---

The model card is the README of the Hugging Face repository `bigscience/bloomz`, which holds the released 176-billion-parameter BLOOMZ weights; the repository was created on 2022-09-17, the weights and the configuration were uploaded the same day and the README was added on 2022-10-11. The card links the paper [[muennighoff2022crosslingual]] and the xP3 dataset, and gives the licence of the weights.

## What it shows

- BLOOMZ & mT0 are a family of models capable of following human instructions in dozens of languages zero-shot, obtained by finetuning the BLOOM and mT5 pretrained multilingual language models on the crosslingual task mixture xP3; the resulting models are capable of crosslingual generalization to unseen tasks and languages (Model Summary).
- The 176B checkpoint of this repository is `bigscience/bloomz`, the largest model of the family table the card heads "Multitask finetuned on xP3. Recommended for prompting in English." (Model Summary, the family table).
- Its licence is `bigscience-bloom-rail-1.0` (front matter), and its languages are those of the BLOOM pretraining and the xP3 finetuning (front matter; Model Summary).
- The architecture is the same as BLOOM's, and the card refers to the `config.json` file for it (Training, "Model").
- The finetuning ran for 498 steps over 2.09 billion tokens in bfloat16 precision, on 288 A100 80GB GPUs over 36 nodes, orchestrated with Megatron-DeepSpeed and DeepSpeed (Training).
- The card cites the paper as `muennighoff2022crosslingual`, "Crosslingual generalization through multitask finetuning", arXiv preprint arXiv:2211.01786, year 2022 (Citation).

## Limits

- The card gives no parameter count of its own beyond the "176B" of the family table and the sidebar of the repository, and no architectural numbers: it says the architecture is the same as BLOOM's and refers to the configuration file.
- The card gives no release date; the repository record gives its creation, 2022-09-17, the weights and the configuration were uploaded the same day and the README was added on 2022-10-11.
- It does not state the finetuning optimizer, learning rate or schedule; Table 3 of the BLOOM report gives them (constant 2e-5, global batch 2048).