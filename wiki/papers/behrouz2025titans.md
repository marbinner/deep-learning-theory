---
type: paper
title: "Titans: Learning to Memorize at Test Time"
authors: [Ali Behrouz, Peilin Zhong, Vahab Mirrokni]
year: 2025
venue: "Advances in Neural Information Processing Systems 38 (NeurIPS 2025), Main Conference"
doi: 10.52202/085713-3786
arxiv: "2501.00663"
summary: Designs a long-term memory module for sequence models whose weights are updated at each token by the gradient of an associative-memory loss, with momentum and a forgetting gate, and the Titans architectures that pair it with attention.
review: draft
---

## What it shows

- Designs a long-term memory module that treats its sequence processing as online learning: at each token its weights take a step of gradient descent on an associative-memory loss between what the module maps the key of the token to and its value, with a momentum term carrying the surprise of recent tokens and a data-dependent forgetting gate that scales the previous weights (Section 3.1, Eqs. 8-14). The loss is minimized in an inner loop at test time while the projections of the keys and values are outer-loop parameters of the architecture.
- Shows the inner-loop update is gradient descent with momentum and weight decay, and gives a chunkwise reformulation (Section 3.2, Eqs. 16-18) that computes it with matrix multiplications and a parallel associative scan, so training is fast and parallelizable; the parameters of the update may be made functions of a chunk instead of of each token, at the cost of expressive power.
- Reads the memory in a memory perspective shared with recurrent models and attention: attention is a short-term memory with a growing key-value store, and the module is a long-term memory that compresses the past into its weights; retrieval is a forward pass without weight update (Eq. 15), and a set of learnable input-independent "persistent memory" parameters is prepended to the sequence to store task knowledge (Section 3.3).
- Proposes three ways to combine the module with attention, as the Titans architectures: memory as a context (MAC), memory as a gate (MAG) with sliding-window attention, and memory as a layer (MAL) (Section 4), plus the module alone as a sequence model.
- Reports experiments on language modelling, commonsense reasoning, needle-in-a-haystack, BABILong, time series and DNA modelling at four scales of 170M, 340M, 400M and 760M parameters (the language-modelling and commonsense-reasoning results are reported at 340M, 400M and 760M), that the Titans variants beat Transformers and modern linear recurrent models at the same scale, scale to context windows larger than 2M tokens, and that deep memory modules help (Section 5).
- States Theorem 4.1: in state-tracking tasks, Titans can solve problems beyond constant-depth threshold circuits, unlike Transformers, diagonal linear recurrent models and DeltaNet, which are limited to them.

## Limits

The experiments are at 170M-760M parameters, and the authors write that they were "working on finalizing the results of larger models" for the next version (Section 5).The architecture is a proof of concept: the memory module is a simple MLP, the three Titans variants are compared on small-scale models, and the memory-perspective reading of attention and recurrent models as memories is the authors' framing rather than a measurement. The expressivity result is about state-tracking tasks only.
