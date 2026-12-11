---
type: paper
title: "Self-Attention with Relative Position Representations"
authors: [Peter Shaw, Jakob Uszkoreit, Ashish Vaswani]
year: 2018
venue: "Proceedings of the 2018 Conference of the North American Chapter of the Association for Computational Linguistics: Human Language Technologies, Volume 2 (Short Papers) (NAACL 2018), 464–468"
arxiv: "1803.02155"
doi: 10.18653/v1/N18-2074
summary: "Extends self-attention with learned representations of the relative positions between sequence elements, added inside the attention layer, and reports BLEU gains over absolute position encodings on WMT 2014 translation."
review: draft
---

## What it shows

- Extends self-attention to consider the pairwise relationships between input elements: the edge between two elements is represented by learned vectors, one added to its value and one to its key inside the attention layer, so that the value a position reads is its projected input plus its edge vector, and the compatibility of a pair compares the projected query with the projected key plus its edge vector (Section 3.1, Eqs. (3) and (4)). The [[Relative position representations|entry]] keeps the formulas with the symbols the source writes.
- Defines relative position representations for linear sequences: the edge label is the offset between the two positions, clipped to a maximum absolute distance $k$, and the edge vectors are two learned tables, one vector per offset (Section 3.2). The paper hypothesises that precise relative position information is not useful beyond the clipping distance, and that clipping lets the model generalize to sequence lengths not seen during training.
- Splits the compatibility computation into a content term and a position term so that both stay matrix multiplications, which cuts the storage of the representations from `O(h n^2 d_a)` to `O(n^2 d_a)` by sharing them across heads, where `h` is the number of attention heads, `n` the sequence length and `d_a` the dimension of an edge vector; the implementation cost a modest 7% decrease in steps per second in the machine-translation experiments, where the big model kept the same model and batch sizes on P100 GPUs as Vaswani et al. and the base model trained on 8 K40 GPUs (Sections 3.3, 4.1).
- On WMT 2014 English-to-German and English-to-French translation, the base Transformer with relative position representations instead of sinusoidal position encodings reaches 26.8 and 38.7 BLEU against 26.5 and 38.2 for the baseline, and the big model 29.2 and 41.5 against 27.9 and 41.2 (Table 1, Section 4.2). The authors report no benefit from adding sinusoidal position encodings on top of the relative ones (Section 4.2).
- Ablations on the base model: BLEU varies by at most 0.1 over the clipping distances $k \in \{2, 4, 16, 64, 256\}$ the paper tried (Table 2); keeping the relative position term only in the compatibility function costs 0.0 BLEU on English-to-German, dropping the key term costs 0.5, and dropping both costs as much as removing position information altogether (Table 3, Section 4.3).

## Limits

- The improvements are measured on two WMT 2014 translation tasks with base and big Transformer models; the paper states no result on any other task or model.
- The clipping distance is justified by a hypothesis ("We hypothesized that precise relative position information is not useful beyond a certain distance"), not by a theorem; the ablation of Table 2 is on the base model and the development set.
- The relative position representations are trained end to end with the rest of the model; the paper does not study what the tables learn or how they behave at lengths beyond those seen in training.
- The paper casts the method as an instance of relation-aware self-attention for arbitrary graph-labeled inputs but leaves that generalisation to future work (Section 5).
