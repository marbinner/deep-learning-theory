---
type: paper
title: "No Free Swap: Protocol-Dependent Layer Redundancy in Transformers"
authors: [Gabriel Garcia]
year: 2026
venue: "arXiv preprint"
arxiv: "2605.16234"
summary: Compares replacement and interchange (swapping) as tests of transformer layer redundancy and reports that the two protocols can disagree, changing which layers look removable and how much pruning costs.
review: draft
---

## What it shows

- Defines two output-grounded swap-KL protocols: replacement overwrites one layer's weights with another's and measures KL of the next-token distribution, while interchange exchanges two layers' weights and measures the same KL (Section 3.1, Definition 1 and Remark 1).
- Reports that across all tested model-pair combinations the interchange distance is at most the replacement distance, and that the gap is negligible for models with absolute positional embeddings and largest for deep well-trained RoPE models (Section 3.1, Remark 2, and Section 4.4).
- Reports on GPT-2-Medium that 18 of 276 pairs are strongly swap-similar and 98 fall below the 0.10 conditional threshold (including the 18 strong pairs), and that removing one swap-similar layer costs about 5-6% perplexity, while removing several costs superlinearly more (Section 4.1, Tables 2 and 3).
- Reports under a matched WikiText-2 evaluator that on Qwen3-8B interchange-guided removal costs +10.2% perplexity at 3 layers against +48.1% for replacement-guided removal, while on Llama-3.1-8B the two protocols tie at +40.3% and +39.1% despite interchange KL being lower on adjacent pairs (Section 4.2, Tables 4 and 6).
- Reports that the replacement-interchange gap on Pythia-410M and Pythia-1.4B grows from initialization to convergence, and that controlled ablations tie the gap to layer distance and training duration rather than positional-encoding type alone (Section 4.4, Figure 4).

## Limits

The paper is empirical and explicitly claims no formal guarantees from swap-KL to removal safety. Its matched 8B comparisons cover Qwen3-8B and Llama-3.1-8B with bootstrap intervals and Mistral-7B-v0.1 without them and with a proxy replacement row; its training-trajectory analysis covers Pythia-410M and 1.4B. It does not solve joint multi-layer optimization and notes that its cross-family comparisons should be read ordinally.
