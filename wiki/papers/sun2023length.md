---
type: paper
title: "A Length-Extrapolatable Transformer"
authors: [Yutao Sun, Li Dong, Barun Patra, Shuming Ma, Shaohan Huang, Alon Benhaim, Vishrav Chaudhary, Xia Song, Furu Wei]
year: 2023
venue: "Proceedings of the 61st Annual Meeting of the Association for Computational Linguistics (Volume 1: Long Papers), pages 14590-14604"
arxiv: "2212.10554"
doi: 10.18653/v1/2023.acl-long.816
summary: Introduces xPos, a rotary position embedding with an exponential decay on the rotation, stronger in the high-frequency pairs, and blockwise causal attention at inference, and reports lower perplexity than RoPE and ALiBi beyond 1024 tokens.
review: draft
---

## What it shows

- Defines attention resolution as a scalar computed from a sequence of expected attention scores by relative distance, as a measure of how well an attention head tells positions apart, and argues that the score should decrease with distance (Section 3.1, Eq. (3)).
- Proposes Extrapolatable Position Embedding (xPos), which generalizes the form of the [[RoPE|rotary position embedding]] by adding an exponential decay to the rotation matrix; under the assumption that the expected angle of a query is at most that of a key, it bounds the expected score at a relative distance above, up to a constant, by a sum over the pairs of coordinates of a cosine of the distance times the pair's angle, weighted by a power of the pair's decay factor, and uses that sum as an estimate of the expectation (Section 3.2, Eqs. (4)-(10); Section 4.3).
- Sets the decay factors by hand as a linear function of the pair's index, a value in the unit interval that is smaller for the high-frequency pairs whose angles are large, so that their oscillation is damped while the low-frequency pairs keep a decay near one; reports that a numerical optimization of the factors was unstable and depended on the initialization (Section 3.2, Eq. (9)).
- Uses blockwise causal attention at inference only: for a pre-training length, the query is divided into blocks of half that length and each block attends to itself and to the preceding block, reusing the keys and values of the overlap, while training uses ordinary causal attention (Section 3.3).
- Pre-trains models of 1024 hidden dimensions, 16 heads and 24 layers, with a maximum training length of 1024 tokens, on a subset of the Pile, and evaluates perplexity on arXiv documents at lengths from 256 to 4096 (Section 4.1; Section 4.2, Table 2).
- Reports lower perplexity than the transformer with sinusoidal embeddings, ALiBi and RoFormer at every length in Table 2: its model reaches 34.3, 27.55, 23.31, 21.6 and 20.73 perplexity at 256, 512, 1024, 2048 and 4096 tokens, against 38.09, 30.38, 25.52, 73.6 and 294.45 for RoFormer, and it is the only method whose perplexity falls as the evaluation length grows (Table 2, Section 4.2).
- Reports that removing the rotation from xPos, keeping only the decay, raises perplexity on the validation set from 17.54 to 33.68, and that the rotary baseline reaches 17.74 (Table 4, Section 4.4.1).
- States its own limitations: it treats causal language modeling, and integrating the method into bidirectional attention such as masked language modeling would need additional work, and xPos costs about 6% more at inference than absolute position embeddings (Limitations).

## Limits

- The comparison holds one architecture and one pre-training corpus fixed, and the models are trained from scratch by the authors under their own single pre-training configuration, with no variance over runs reported; the perplexity numbers are on arXiv documents, not on a downstream task.
- The paper gives no value of the constant that sets the decay factors and no proof that the chosen factors maximize attention resolution: it says that they were set by hand after numerical optimization proved unstable, and that the result is sub-optimal.
- The evaluation at 2048 and 4096 tokens uses blockwise causal attention for every method, so the extrapolation numbers of the encodings are measured together with that inference procedure, and the paper's own ablation shows that xPos without it reaches 28.43 perplexity at 4096 tokens, against 20.73 with it (Table 5).
- The paper reports results only for causal language modeling at these sizes; it keeps the rotary base at 10000 in all its experiments and reports no test of the decay with another base, and it says that bidirectional attention would need additional work.
