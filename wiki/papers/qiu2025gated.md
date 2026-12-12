---
type: paper
title: "Gated Attention for Large Language Models: Non-linearity, Sparsity, and Attention-Sink-Free"
authors: ["Zihan Qiu", "Zekun Wang", "Bo Zheng", "Zeyu Huang", "Kaiyue Wen", "Songlin Yang", "Rui Men", "Le Yu", "Fei Huang", "Suozhi Huang", "Dayiheng Liu", "Jingren Zhou", "Junyang Lin"]
year: 2025
venue: "Advances in Neural Information Processing Systems 38 (NeurIPS 2025), pp. 110931-110957"
arxiv: "2505.06708"
doi: "10.52202/085713-3345"
summary: Compares 30 gating variants of softmax attention in 15B mixture-of-experts and 1.7B dense models, and finds that a head-specific sigmoid gate on the attention output improves performance and training stability.
review: draft
---

## What it shows

- Compares gating on softmax attention — positions after the query, key and value projections, after the scaled dot-product attention (SDPA) output and after the final output layer, headwise and elementwise, head-specific and head-shared, multiplicative and additive, sigmoid and SiLU — in 15B mixture-of-experts models (2.54B activated, 128 fine-grained experts, top-8 softmax routing) and 1.7B dense models trained on up to 3.5T tokens; the paper describes the comparison as over 30 variants (Section 2.2, Section 3.1, Table 1).
- Finds that a head-specific sigmoid gate applied to the SDPA output (position `G_1`, Eq. (5)) is the most effective variant: it lowers perplexity by up to 0.2 and raises MMLU by 2 points over the baseline, outperforming parameter-expanding baselines that add more key-value or query heads or more experts (Section 1, Section 3.2.1, Table 1).
- Reports that the gate makes training more stable: loss spikes largely disappear, larger learning rates and batch sizes become usable, and a 48-layer 1.7B model that diverges at a maximum learning rate of $8\times 10^{-3}$ without the gate trains and improves with it (Section 3.2.2, Table 2, Figure 1).
- Attributes the gain to two factors: the value and output projections compose into one low-rank linear map, and gating at the SDPA output or after the value projection inserts a non-linearity between them, which raises expressiveness (Section 4.1, Eqs. (6)–(8), Table 3); and the gating scores are sparse and depend on the current query, which introduces input-dependent sparsity in the SDPA output (Section 4.2, Table 4).
- Reports that head-specific, query-dependent sigmoid gating of the SDPA output removes the attention sink — the share of attention going to the first token falls from an average of 46.7% to 4.8% across layers — and reduces massive activations, while gating only after the value projection or shared across heads does not remove the sink (Section 4.3, Figure 2, Table 4).
- Reports that the gated models extend better in context length: with the RoPE base raised from 10k to 1M and continued training to 32k, YaRN extension to 128k costs the gated models less within the original 32k range, and at 64k and 128k they score well above the baseline on RULER, though within the 32k training length the gated models only slightly outperform the baseline (Section 4.4, Table 5).
- Reports that the parameters and flops the gate adds are small and the wall-time latency it introduces is under 2% (Section 3.1).

## Limits

- The evidence is empirical: the paper's own limitations say it provides no rigorous theoretical explanation of how attention sinks influence generalization to longer sequences, and that the broader implications of non-linearity for training dynamics remain under-explored.
- The experiments are at 15B (MoE, 2.54B activated) and 1.7B dense parameters on up to 3.5T tokens with a context length of 4096, except the long-context runs; the authors say they scale up on these insights but the analysis itself is at these sizes.
- The comparison of gated and ungated models at matched parameter count reduces the feed-forward width when gating is added, so the gain is not purely an effect of the gate at fixed width (Section 3.2.2, Table 2).
