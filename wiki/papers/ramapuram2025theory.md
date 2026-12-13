---
type: paper
title: "Theory, Analysis, and Best Practices for Sigmoid Self-Attention"
authors: [Jason Ramapuram, Federico Danieli, Eeshan Dhekane, Floris Weers, Dan Busbridge, Pierre Ablin, Tatiana Likhomanenko, Jagrit Digani, Zijin Gu, Amitis Shidani, Russ Webb]
year: 2025
venue: "International Conference on Learning Representations (ICLR) 2025"
arxiv: "2409.04431"
summary: Replaces the softmax of self-attention with an element-wise sigmoid of the logits, proves that the resulting transformers are universal approximators, and matches softmax attention in experiments.
review: draft
---

## What it shows

- Defines **sigmoid attention**: self-attention in which the row-wise softmax of the scaled query-key products is replaced by an element-wise logistic sigmoid of those products plus a scalar bias, so that the weights of a row are computed independently of one another and need not sum to one; the bias is set to the negative logarithm of the sequence length by default (Section 2, Eq. (3), and Appendix E).
- Proves that a transformer built from sigmoid attention layers, with at least four heads and shifts in both the query and the key, can approximate any continuous permutation-equivariant sequence-to-sequence function on a compact set to arbitrary precision, the counterpart of the universal-approximation theorem for softmax attention (Theorem 3.1).
- Bounds the spectral norm of the Jacobian of a sigmoid attention layer in terms of the norms of the projection matrices and the average squared norm of the input tokens, and reports that the bound grows like the square of the radius of a ball that contains the inputs, while the Jacobian of softmax attention can grow exponentially in the square of the radius (Theorem 3.2 and the discussion after it).
- Reports that the forward floating-point operations per token of the layer are of the same order as those of softmax attention (Section 3.3, Table 1), and introduces FlashSigmoid, an implementation of the sigmoid kernel on the pattern of FlashAttention2 that is up to 17% faster than FlashAttention2 in inference on H100 GPUs (Section 4, Figure 1).
- Reports experiments in supervised image classification with ViT-B/16, self-supervised image representation learning with SimCLR, BYOL and MAE, speech recognition with a transformer and a conformer on LibriSpeech, and autoregressive language modelling at 1B and 7B parameters on RedPajama: with LayerScale, QK normalization, the bias and, at the longer context, hybrid normalization, sigmoid attention matches softmax attention in the settings tried (Section 5, Tables 2 and 3, Figures 2 and 22).
- Identifies the large norm of the attention output at initialization as the difficulty of training sigmoid attention, and reports that it is modulated by ALiBi, whose relative bias moves the initial logit mass to the zero region, by initializing the attention-logit bias as a negative offset proportional to the logarithm of the sequence length, or by hybrid normalization (Section 5.1).

## Limits

- The main language-model comparison is at 1B parameters, with a further comparison at 7B; at a context length of 4096 tokens the paper reports gradient-norm spikes and a slight gap to softmax attention, and uses hybrid normalization to stabilize that run and the 7B models (Appendix A).
- In speech recognition the paper reports that sigmoid attention without QK normalization or with post-LayerNorm is unstable, and that the CAPE positional encoding was the most unstable choice for it (Section 5.4, Appendix A).
- The universal-approximation theorem is an existence result about a transformer with at least four heads; it says nothing about the networks trained in the experiments.
- The Jacobian bound is a worst-case bound; the paper says it does not inform the average-case Lipschitz constant (Section 3.2).
