---
type: paper
title: "Jamba: A Hybrid Transformer-Mamba Language Model"
authors: ["Opher Lieber", "Barak Lenz", "Hofit Bata", "Gal Cohen", "Jhonathan Osin", "Itay Dalmedigos", "Erez Safahi", "Shaked Meirom", "Yonatan Belinkov", "Shai Shalev-Shwartz", "Omri Abend", "Raz Alon", "Tomer Asida", "Amir Bergman", "Roman Glozman", "Michael Gokhman", "Avashalom Manevich", "Nir Ratner", "Noam Rozen", "Erez Shwartz", "Mor Zusman", "Yoav Shoham"]
year: 2024
venue: "arXiv preprint"
arxiv: "2403.19887"
summary: "Introduces Jamba, a hybrid decoder that interleaves Transformer attention and Mamba layers with mixture-of-experts feed-forward blocks, and releases a 52B-parameter model with a 256K-token context."
review: draft
---

## What it shows

- Introduces Jamba, a hybrid decoder architecture that interleaves Transformer attention layers with Mamba state-space layers and replaces some feed-forward blocks by a mixture of experts (Abstract, Section 2).
- The released model has 52B total and 12B active parameters, 4 Jamba blocks of 8 layers, an attention-to-Mamba ratio of 1:7, and MoE on every other layer with 16 experts of which the top 2 act on each token (Section 2, Section 3.1).
- Its Mamba layers apply RMSNorm, it uses grouped-query attention and the SwiGLU activation, it has a 64K BPE vocabulary, and it uses no explicit positional information (Section 2, Section 6.5).
- Reports that the hybrid architecture supports contexts up to 256K tokens and a KV cache of 4GB at that length, and compares it with Transformer and pure-Mamba models in ablations (Section 2, Section 6).

## Limits

- The report describes and evaluates its own released model; it proves no theorem and gives no general guarantee for the architecture.
- It does not report the number of pretraining tokens, the optimizer, the schedule or the batch size of the released model.
- The Jamba-1.5 report restates the main capacities of Jamba-1.5 (9 blocks of 8 layers, the 1:7 attention-to-Mamba ratio, MoE every other layer with 16 experts and top 2, the width of 8192 and the 64 query and 8 key-value heads) and refers to this paper for the detailed description of the architecture.
