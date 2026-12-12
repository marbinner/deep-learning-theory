---
type: paper
title: "OLMoE: Open Mixture-of-Experts Language Models"
authors: ["Niklas Muennighoff", "Luca Soldaini", "Dirk Groeneveld", "Kyle Lo", "Jacob Morrison", "Sewon Min", "Weijia Shi", "Pete Walsh", "Oyvind Tafjord", "Nathan Lambert", "Yuling Gu", "Shane Arora", "Akshita Bhagia", "Dustin Schwenk", "David Wadden", "Alexander Wettig", "Binyuan Hui", "Tim Dettmers", "Douwe Kiela", "Ali Farhadi", "Noah A. Smith", "Pang Wei Koh", "Amanpreet Singh", "Hannaneh Hajishirzi"]
year: 2024
venue: "International Conference on Learning Representations (ICLR) 2025"
arxiv: "2409.02060"
summary: Introduces OLMoE, a fully open 6.9-billion-parameter mixture-of-experts language model with 1.3 billion active parameters, trained on 5 trillion tokens, and its experiments on the design choices of MoE training.
review: draft
---

## What it shows

- **OLMoE-1B-7B is a sparse mixture-of-experts decoder-only Transformer with 6.9 billion parameters in all and 1.3 billion active on one token** (Section 1, Table 10), built from 16 layers of width 2048 and 16 attention heads (Appendix B, Table 10), and pretrained on 5,033 billion tokens of OLMoE-Mix, with 100 billion more annealing tokens (Section 2, Appendix B, Table 10).
- **The mixture-of-experts layer** (Section 2, Eq. (1)) replaces the feed-forward network of every layer with a module of 64 fine-grained experts of width 1024, of which a learned router selects the top 8 for each token and weights their outputs by their routing probabilities, the softmax of the router over all experts; the routing is dropless token choice, no expert is shared and no dense model is upcycled (Table 1).
- **The training loss** is the cross entropy plus a load-balancing loss with weight 0.01 and a router z-loss with weight 0.001 (Section 2, Eq. (2); Section 4.1.6 and 4.1.7), and the report finds that both improve the training and validation losses, and that the router z-loss also improves downstream performance.
- **The design choices of Section 4 are each measured by an experiment in which one setting is varied**: fine-grained experts beat a few large ones at the same budget (4.1.2), a shared expert performs slightly worse than the routed experts it replaces (4.1.3), token choice beats expert choice at the same token budget (4.1.4), training from scratch catches up with sparse upcycling at 25% of the dense model's compute budget rather than 120% (4.1.5), and RMSNorm, QK-norm, a truncated normal initialization and a smaller AdamW epsilon each help stability or performance (4.2.2 to 4.2.6).
- **OLMoE-1B-7B-0125**, the version of January 2025, keeps the pretraining data mix of the first stage and anneals on 100 billion tokens of a curated mix drawn from the Dolmino dataset, and is adapted with the post-training recipe of Tülu 3: an improved supervised fine-tuning mix, better sampled direct preference optimization data and a proximal policy optimization step with verifiers (Appendix I). The report measures the new model above the September 2024 one, by 1.6 points on average on OLMoE (Table 16) and by about 10 points on the benchmark average of Tülu after adaptation (Table 17).
- **The analysis of Section 5** reports that the router saturates early in pretraining, that there is no strong co-activation among the experts of one layer, with few exceptions, and that they specialize by domain and by vocabulary.

## Limits

- The report gives no parameter count of its own beyond the rounded 6.9 billion total and 1.3 billion active of Table 10; the exact count of the released weights is on Hugging Face, not in the paper.
- Its architecture table (Appendix B, Table 10) gives the settings of the September 2024 model and of the design experiments; for the January 2025 release it states the changes to the data and to the adaptation and says nothing about the architecture.
- The report gives no number of key and value heads and no head dimension; its Figure 2 shows the normalization before the attention and before the feed-forward module, while the text and Table 10 do not state the placement. It names the load-balancing loss of Section 4.3 as not used during adaptation, while Appendix B says it is included during both supervised fine-tuning and direct preference optimization.
