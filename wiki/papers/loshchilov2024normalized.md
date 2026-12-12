---
type: paper
title: "nGPT: Normalized Transformer with Representation Learning on the Hypersphere"
authors:
  - Ilya Loshchilov
  - Cheng-Ping Hsieh
  - Simeng Sun
  - Boris Ginsburg
year: 2025
venue: "International Conference on Learning Representations (ICLR) 2025"
arxiv: "2410.01131"
summary: Proposes the normalized Transformer (nGPT), in which every embedding and attention and MLP matrix is normalized along its embedding dimension to unit norm, as is every hidden state, and each block moves the state by learnable eigen rates.
review: draft
---

## What it shows

- It proposes the normalized Transformer (nGPT), in which all vectors forming the embeddings, the MLP, the attention matrices and the hidden states are normalized to unit norm, so that the token stream travels on the surface of a hypersphere and each layer contributes a displacement towards the target output predictions (Section 2.2.2; Section 2.6).
- It replaces the residual update of the baseline transformer, which adds the output of each block to the hidden state after normalizing the input, by an update in which the hidden state moves towards the normalized output of the block and is renormalized to the unit sphere, with learnable per-coordinate eigen learning rates that set the size of the step (Section 2.2.2, Eqs. (10)-(11); Table 1).
- It removes the normalization layers of the baseline (RMSNorm or LayerNorm) and instead normalizes, after each training step, every matrix and embedding along its embedding dimension: the input and output embeddings, the query, key, value and output projections of attention, and the two projections and the output projection of the MLP (Section 2.6).
- It normalizes the queries and keys of each head to unit norm before their dot product, with learnable per-head scaling factors, and changes the softmax scaling from $1/\sqrt{d_k}$ to $\sqrt{d_k}$ (Section 2.3.2, Eqs. (15)-(16)).
- It reports that on OpenWebText, nGPT reaches the validation loss that the baseline reaches with 4 to 20 times more tokens, the factor growing with the context length (1k, 4k, 8k) at 0.5B and 1B parameters (Section 3.1; Figures 1-2).
- It reports that the baseline's attention matrices have much higher condition numbers than nGPT's, and that nGPT keeps a fixed norm for its embeddings while the baseline's vary widely (Section 3.2; Figures 4-5).
- It reports ablations showing that the scaling factors and the eigen learning rates can largely be replaced by single scalars or fixed values with a slight degradation, and that removing the normalization of the queries and keys saves about 12% of the time per step (Appendix A.9, Tables 5 and 6).

## Limits

- The experiments are OpenWebText with models of 0.5B and 1B parameters and context lengths of 1k, 4k and 8k tokens; the paper also evaluates length extrapolation on PG19, from 1K to 32K, and few-shot translation on WMT14-FR-EN (Appendix A.8; Figure 10). The authors say future work should explore scaling nGPT to larger network sizes, real-world datasets and a broader range of tasks (Section 3; Section 5).
- The time per step of nGPT is about 80% higher than the baseline's at 4k context and 60% higher at 8k, because of the normalization steps, which the authors say is not yet optimized (Appendix A.5).
- The paper's interpretation of the updates as a variable-metric optimizer and the normalization as a retraction in Riemannian optimization is the authors' framing (Section 5; Appendix A.4); the empirical gains are the reported loss and accuracy results.