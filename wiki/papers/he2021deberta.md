---
type: paper
title: "DeBERTa: Decoding-enhanced BERT with Disentangled Attention"
authors: [Pengcheng He, Xiaodong Liu, Jianfeng Gao, Weizhu Chen]
year: 2021
venue: International Conference on Learning Representations (ICLR)
arxiv: "2006.03654"
summary: "The paper that introduces DeBERTa, a BERT-family encoder whose disentangled attention scores each token pair from content and relative-position vectors, and whose enhanced mask decoder adds absolute positions before masked-token prediction."
review: draft
---

## What it shows

- On the GLUE development set, DeBERTa-large — 24 layers of width 1024, pre-trained on about 78G of text — averages 90.00 across eight tasks against 88.82 for RoBERTa-large and 89.46 for ELECTRA-large, both pre-trained on 160G, and reaches a state-of-the-art MNLI of 91.1/91.1 (Table 1).
- On the base models, DeBERTa-base — 12 layers of width 768, the same 78G — outperforms RoBERTa-base and XLNet-base on MNLI, SQuAD v1.1 and SQuAD v2.0, for example +1.2% over RoBERTa-base on MNLI-m (88.8% vs. 87.6%) (Table 3).
- An ablation on base models attributes the gain to the components: removing the enhanced mask decoder (EMD), the content-to-position or the position-to-content term of the disentangled attention each lowers the score on MNLI, SQuAD and RACE, and re-pre-training RoBERTa on the same data does not close the gap (Table 4 and Section 5.2.1).
- A 1.5-billion-parameter variant — 48 layers, hidden size 1536, 24 heads, pre-trained on 160G with a 128K vocabulary — surpasses the human baseline on SuperGLUE for the first time in macro-average score (89.9 vs. 89.8 as of December 29, 2020), and its ensemble tops the leaderboard as of January 6, 2021 (90.3 vs. 89.8) (Section 5.3).
- The disentangled attention of Section 3.1 scores a token pair as the sum of a content-to-content, a content-to-position and a position-to-content term, the position-to-position term being removed; its efficient implementation (Algorithm 1) stores the relative-position embeddings once per layer and cuts the space complexity to $O(kd)$ with a maximum relative distance $k = 512$ (Section 3.1.1).
- The enhanced mask decoder incorporates absolute positions after all Transformer layers but before the softmax of the masked-token prediction; two weight-shared layers take the absolute position embedding as their first input, and when it takes the hidden states and has a single layer it is the BERT decoder layer (Section 3.2, Appendix A.8).
- The extra parameters of the disentangled attention are $2L d^2 + 2k d$, about 14M on the base model (a 12% increase), and the extra computation about 30% over BERT or RoBERTa; sharing the position and content projections makes the parameter count equal to RoBERTa's (Appendix A.7).
- SiFT, a virtual adversarial fine-tuning that perturbs the normalized word embeddings, improves the 1.5B model from 91.17 to 91.93 in average score on the GLUE development set; it is applied only to the DeBERTa1.5B model, on both SuperGLUE test (Table 5) and GLUE development (Table 12) in the paper (Section 4).

## Limits

- The base model's parameter count is given only in the ablation Table 13, as "DeBERTa-base 134M"; the released checkpoint's own count is not stated anywhere in the paper.
- The 1.5B model differs from the released base and large checkpoints: shared position and content projections, a convolution layer beside the first Transformer layer and a 128K vocabulary (Section 5.3); the paper does not say which of the released checkpoints on Hugging Face carry these modifications.
- The comparisons of Section 5.1 are on development sets, not test sets; the paper gives no test-set numbers for the base models.
- SiFT is applied only to the DeBERTa1.5B model, reported on both the SuperGLUE test set (Table 5) and the GLUE development set (Table 12), and the paper defers a comprehensive study of it to future work (Section 4).