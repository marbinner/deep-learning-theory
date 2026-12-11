---
type: paper
title: "Gated Linear Attention Transformers with Hardware-Efficient Training"
authors: ["Songlin Yang", "Bailin Wang", "Yikang Shen", "Rameswar Panda", "Yoon Kim"]
year: 2024
venue: "Proceedings of the 41st International Conference on Machine Learning (ICML 2024), PMLR 235:56501-56523"
arxiv: "2312.06635"
summary: Introduces gated linear attention, whose matrix-valued state is decayed by a data-dependent gate, gives a hardware-efficient chunkwise algorithm for training it, and trains GLA Transformers at 340M and 1.3B parameters.
review: draft
---

## What it shows

- Gives an I/O-aware chunkwise algorithm for linear attention, FlashLinearAttention, in a version that materializes the chunk-level hidden states and one that does not, and reports it faster than FlashAttention-2 as a standalone layer even at a sequence length of 1K (Section 3, Figure 2).
- Defines gated linear attention: a linear attention layer whose matrix-valued state is multiplied at each step by a diagonal gate, with the gate computed from the token by a linear layer of rank 16, a sigmoid and a temperature of 16 (Section 4.1, Eq. (3), and Section 4.4).
- Derives a chunkwise parallel form for the gated layer, so that training takes time linear in the sequence length, and adapts FlashLinearAttention to it with two levels of chunking and a closed form for the gradient of the gate (Sections 4.2, 4.3).
- Trains 340M and 1.3B GLA Transformers on 15B and 100B tokens of SlimPajama, and reports that both GLA and Mamba perform comparably to a LLaMA-architecture Transformer++ baseline, while GLA scores above RetNet on the average at both scales and on every task at 1.3B (Section 5.2, Table 2).
- Reports that on FDA and SWDE the subquadratic models, GLA among them, fall far below Transformer++, while on SQUAD they score above Transformer++ at both scales, and that GLA scores above the other subquadratic models on FDA and SWDE at both scales and on SQUAD at 1.3B (Table 3).
- Reports that a 1.3B GLA model trained on 2K-length contexts extrapolates better than Mamba and RetNet in most position buckets on the PG19 test set, that GLA and RetNet generalize to 18K on the SlimPajama test set while Mamba struggles beyond 4K, and that training on 24K-length contexts through truncated backpropagation over 2K segments changes the perplexity of GLA only marginally against direct training on 8K-length contexts (Section 5.2, Figure 5).
- Reports an ablation on the 340M model trained for 7B tokens, measured by the average perplexity of the last 200 training steps: 14.77 with the data-dependent gate, 15.56 with a data-dependent scalar gate, 16.55 with the data-independent decay of RetNet, and 23.21 with no gate at all (Table 4).

## Limits

- The experiments are at 340M and 1.3B parameters on 15B and 100B tokens; the authors say they could not run larger-scale experiments, and that how GLA scales to larger models and datasets is unclear (Section 5.4).
- The comparison with softmax attention on recall-intensive tasks is unfavourable: on FDA and SWDE the 1.3B GLA model scores 19.9 and 50.6 against 27.4 and 66.6 for Transformer++ (Table 3).
- The length-extrapolation evidence is at contexts of 2K, 8K and 24K, the last through truncated backpropagation over 2K-length segments; the text reports that GLA generalizes to 18K on the SlimPajama test set and the abstract reports sequences longer than 20K (Section 5.2, Figure 5).
- The efficiency claims are measurements of the paper's own implementation on a single H100 GPU (Section 3.3, Figure 2; Section 5.3, Figure 6).
