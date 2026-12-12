---
type: paper
title: "Forgetting Transformer: Softmax Attention with a Forget Gate"
authors: [Zhixuan Lin, Evgenii Nikishin, Xu Owen He, Aaron Courville]
year: 2025
venue: "International Conference on Learning Representations (ICLR) 2025"
arxiv: "2503.02130"
summary: Puts a data-dependent scalar forget gate inside softmax attention, as a bias on the logits of the earlier tokens, and builds the Forgetting Transformer on the LLaMA block and on a "Pro" block that adds four further components.
review: draft
---

## What it shows

- Forgetting Attention, Eq. (11) and its matrix form in Eqs. (12) and (13): the output of a causal attention head is the row-wise softmax of the query-key logits plus a bias that is the sum of the logarithms of the gates of the positions between the two tokens, the gate of a position being a scalar sigmoid of a linear map of its token, with one set of such parameters per head (Section 3).
- The derivation of that form from the parallel form of gated linear attention: the gate of a gated linear attention state turns into a product of the gates of the positions between the two tokens, multiplying its unnormalized scores (Eq. (10)), and replacing its kernel by the exponential dot-product kernel gives softmax attention with a forget gate (Sections 2.2 and 3).
- A hardware-aware implementation of Forgetting Attention as a modification of FlashAttention, which adds the bias to each logit as it is computed and never forms the matrix of the biases of the whole sequence (Section 3 and Appendix E), and the reading of the mechanism as a data-dependent and learnable version of ALiBi: the paper says ALiBi is equivalent to using a fixed, head-specific, data-independent forget gate, one exponential of a fixed slope of its own per head (Section 3).
- The "Pro" block design: on top of the forget gate, a query-key RMSNorm, an output RMSNorm, an output gate, and a simplified data-dependent token shift of the keys and of the values (KV-shift), with the MLP parameters reduced so that the total stays the same (Section 3, Appendix A).
- Empirical comparisons of models the authors trained: 760M-parameter models trained on 48B tokens of LongCrawl64 with a training context length of 16384 tokens, and smaller models in the ablations. FoX has a lower per-token loss within and beyond the training context length than the Transformer with either architecture, and the recurrent baselines Mamba-2, HGRN2 and DeltaNet (Section 4.2, Figure 2); near-perfect needle-in-the-haystack retrieval within the training context length where the recurrent models fail (Section 4.3, Figure 4); the best mean score on the short-context tasks of LM-evaluation-harness and a score on the 14 [[LongBench]] tasks on par with the Transformer's (Section 4.4, Tables 1 and 2); an ablation in which every component of the "Pro" design contributes (Section 4.5, Table 3); and a data-dependent forget gate beating data-independent and fixed ones (Section 4.5, Figure 7).

## Limits

- The evidence is empirical: the paper states no theorem about what Forgetting Attention can or cannot compute or store, and its reading of the mechanism as a data-dependent ALiBi is an equivalence it says is easy to show and does not prove in the text.
- The models are small: the main experiments run up to 760M parameters, 48B tokens and a training context length of 16384 tokens, and the authors say that testing FoX at larger scales is future work (Section 6).
- Only causal sequence modelling is considered; the extension to the non-causal case is left open (Section 6).
- The comparison with the recurrent baselines is made at each model's own parameter count, not at a matched FLOPs budget: the authors say that an exact FLOPs-matched comparison would need a scaling law for the long-context setting and is beyond the scope of the work (Appendix B.2).
