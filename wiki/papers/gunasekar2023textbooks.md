---
type: paper
title: "Textbooks Are All You Need"
authors:
  - "Suriya Gunasekar"
  - "Yi Zhang"
  - "Jyoti Aneja"
  - "Caio César Teodoro Mendes"
  - "Allie Del Giorno"
  - "Sivakanth Gopi"
  - "Mojan Javaheripi"
  - "Piero Kauffmann"
  - "Gustavo de Rosa"
  - "Olli Saarikivi"
  - "Adil Salim"
  - "Shital Shah"
  - "Harkirat Singh Behl"
  - "Xin Wang"
  - "Sébastien Bubeck"
  - "Ronen Eldan"
  - "Adam Tauman Kalai"
  - "Yin Tat Lee"
  - "Yuanzhi Li"
year: 2023
venue: arXiv preprint
arxiv: "2306.11644"
summary: "Introduces phi-1, a 1.3-billion-parameter decoder-only Transformer for Python coding, pretrained on filtered code data and synthetic GPT-3.5 textbooks and finetuned on synthetic exercises, with 50.6% pass@1 on HumanEval."
review: draft
---

## What it shows

- Introduces phi-1, a 1.3-billion-parameter decoder-only Transformer trained for under four days on 8 A100 GPUs on about 6B tokens of filtered web code and about 1B tokens of GPT-3.5 synthetic textbooks and exercises, and reports pass@1 of 50.6% on HumanEval and 55.5% on MBPP (Abstract). The pretraining took under four days; finetuning to phi-1 added 7 hours on the same hardware (Section 2.3).
- Describes the three datasets: a filtered subset of The Stack and StackOverflow of about 6B tokens, selected by a language-model classifier trained on GPT-4 annotations of educational value, a synthetic textbook dataset of under 1B tokens of GPT-3.5-generated Python textbooks, and a CodeExercises dataset of less than 180M tokens of synthetic exercises and solutions used for finetuning; the paper states that these datasets "contain less than 7B tokens", although the rounded upper bounds of its three parts (6B, under 1B and under 180M) sum to a little over 7B (Section 2).
- States the architecture of the 1.3B model as 24 layers, hidden dimension 2048, MLP-inner dimension 8192 and 32 attention heads of dimension 64, with a decoder-only transformer, the FlashAttention implementation of multi-head attention, attention and MLP layers in parallel, rotary position embeddings of rotary dimension 32, and the tokenizer of codegen-350M-mono (Section 2.3).
- States the training: sequence length 2048, next-token prediction, fp16, the AdamW optimizer, a linear-warmup-linear-decay learning-rate schedule, attention and residual dropout of 0.1, 8 Nvidia A100 GPUs with DeepSpeed; pretraining with effective batch size 1024, maximum learning rate 1e-3, warmup over 750 steps, weight decay 0.1 for 36,000 steps, the checkpoint at 24,000 steps taken as phi-1-base, and finetuning with effective batch size 256, maximum learning rate 1e-4, 50 warmup steps and weight decay 0.01 for 6,000 steps (Section 2.3).
- Reports that finetuning on CodeExercises raises HumanEval from 29% for phi-1-base and unlocks the use of external libraries such as Pygame and Tkinter that the finetuning data does not contain (Section 3), and reports results on 50 new problems graded by GPT-4 (Section 4).
- Reports that after pruning more than 40% of CodeExercises by embedding and abstract-syntax-tree similarity to HumanEval, the retrained phi-1 still outperforms the prompted variant of [[StarCoder]] (the paper's Table 3 lists this column as "StarCoder-Prompted") on HumanEval (Section 5).

## Limits

- The paper gives the parameter count as 1.3B and describes the pretraining as roughly 8 passes over 7B tokens, a little over 50B tokens seen in total; the released weights hold 1,418,270,720 parameters.
- The paper states the training precision as fp16 for both pretraining and finetuning (Section 2.3). It does not state a tokenizer vocabulary size, the number of key and value heads or the licence of the weights; it names the tokenizer of codegen-350M-mono, and the released repository gives the vocabulary and the licence.
- The paper says it omits some details of the synthetic data generation for proprietary reasons (Section 1).
