---
type: paper
title: "LoRA: Low-Rank Adaptation of Large Language Models"
authors: [Edward J. Hu, Yelong Shen, Phillip Wallis, Zeyuan Allen-Zhu, Yuanzhi Li, Shean Wang, Lu Wang, Weizhu Chen]
year: 2022
venue: "International Conference on Learning Representations (ICLR 2022)"
arxiv: "2106.09685"
review: draft
summary: Introduces low-rank adaptation, which freezes a pretrained weight matrix and trains a rank-decomposition update, and reports that it matches or beats full fine-tuning of GPT-3 with 10,000 times fewer trainable parameters.
---

## What it shows

> [!notation]
> - $r$ — the rank of the low-rank update.

- Introduces **low-rank adaptation (LoRA)**: for a pretrained weight matrix, the update is represented as a product of two trainable matrices whose inner dimension is the rank $r$, only those two matrices are trained, the first is initialized from a Gaussian and the second at zero, and the layer output adds the product, scaled by a constant over $r$, to the frozen output (Section 4.1, Equation (3)). The paper says that setting $r$ to the rank of the pretrained weight matrix, and training all biases, roughly recovers the expressiveness of full fine-tuning (Section 4.1).
- Reports that on GPT-3 175B, with $r=4$ and only the query and value projections adapted, the checkpoint is about 10,000 times smaller than the full model (350GB to 35MB) and training uses about a third of the VRAM (Section 4.2). The construction adds no inference latency because the frozen weight and the product can be merged before deployment (Section 4.1).
- Reports that LoRA performs on par with or better than full fine-tuning on RoBERTa, DeBERTa, GPT-2 and GPT-3 (Sections 5.2–5.5), and that on GPT-3 it outperforms adapter tuning and prefix tuning at comparable or smaller numbers of trainable parameters.
- Reports an empirical study of the learned updates on GPT-3 175B: a rank as small as one suffices for adapting both the query and value projections on WikiSQL and MultiNLI (Table 6), the top singular directions of the updates learned at rank 8 and rank 64 overlap substantially (Figure 3), and the update correlates more with $W$ than a random matrix does and amplifies directions that $W$ does not emphasize (Table 7).
- Releases an implementation and checkpoints for RoBERTa, DeBERTa and GPT-2.

## Limits

The empirical evidence is for Transformer language models and for the tasks in the paper; the paper says it does not expect a small rank to work for every task or dataset, and gives adapting to a different language as a case where full-rank adaptation could win (Section 7.2). The paper's statement that a rank equal to the rank of the pretrained weights recovers full fine-tuning is informal and not proved. The paper studies only the attention weight matrices and freezes the MLP modules (Section 4.2), and it says that how features learned in pretraining are transformed for a downstream task remains unclear (Section 8). The paper reports settings in which LoRA is below full fine-tuning, for example GPT-3 on WikiSQL ($73.4$ against $73.8$, within the $\pm 0.5\%$ fluctuation the paper reports) and DeBERTa XXL on SST-2 ($96.9$ against $97.2$), as well as settings in which it is above.
