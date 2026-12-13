---
type: paper
title: "RWKV-7 \"Goose\" with Expressive Dynamic State Evolution"
authors: [Bo Peng, Ruichong Zhang, Daniel Goldstein, Eric Alcaide, Xingjian Du, Haowen Hou, Jiaju Lin, Jiaxing Liu, Janna Lu, William Merrill, Guangyu Song, Kaifeng Tan, Saiteja Utpala, Nathan Wilce, Johan S. Wind, Tianyi Wu, Daniel Wuttke, Christian Zhou-Zheng]
year: 2025
venue: "arXiv preprint"
arxiv: "2503.14456"
summary: Introduces RWKV-7 "Goose", a sequence-modeling architecture with a recurrent state of fast weights updated by a generalized delta rule, constant memory and constant inference time per token.
review: draft
---

## What it shows

- The generalized delta rule, Eq. (17): the multi-headed matrix-valued state `wkv` is updated by a diagonal-plus-rank-one transition whose removed amount is a vector-valued in-context learning rate rather than the scalar of the delta rule, with the removal key decoupled from the replacement key (Section 4.1, Eqs. (15)-(17)).
- The architecture of RWKV-7 (Sections 3, 4.1, 4.2 and Appendix F): token shift without data dependency, low-rank projections for the decay, the in-context learning rate, the value residual and the gate, a value residual that interpolates the value precursor of layer 0 into the current layer's, a two-layer MLP with the [[Squared ReLU]] activation at four times the model dimension, and per-head normalization of the state readout.
- The claim that the architecture has constant memory usage and constant inference time per token (Abstract), with the state of one head a $64 \times 64$ matrix (Appendix E).
- Expressivity results (Appendix D): the transition matrix is non-diagonal and input-dependent, and under standard complexity conjectures the architecture can perform state tracking and recognize all regular languages, exceeding the complexity class that transformers are conjectured to be limited to (Merrill et al., 2024).
- The RWKV World v3 dataset of 3,119,194,079,123 tokens (Section 5, Appendix E), and seven released Apache 2.0 models: three Pile models of 0.1B, 0.4B and 1.4B parameters, and four World models of 0.1B, 0.4B, 1.5B and 2.9B parameters trained from RWKV-5 and RWKV-6 checkpoints (Section 6, Table 15).
- The 2.9B model's evaluation: a new 3B state of the art on multilingual tasks and matching the 3B state of the art on English downstream performance, despite training on dramatically fewer tokens than other top models (Abstract, Section 7).

## Limits

- The expressivity results are conditional: they hold under standard complexity conjectures, and the stability guarantee of the transition matrix (Appendix C, Theorem 1) is proved for a time-independent in-context learning rate and a clamped decay, while the model's learning rate and decay are data-dependent.
- The World models were not trained from scratch: the 0.1B and 0.4B were converted from RWKV-5 World checkpoints and the 1.5B and 2.9B from RWKV-6 World v2.1 checkpoints, and then trained on the World v3 corpus, under which some documents were seen two or three times (Section 6).
- The comparisons of Section 7 are against models the authors did not train, at sizes and on datasets the paper does not fully equalize; the paper itself notes the World models saw far fewer tokens than the compared models.
- The low-rank intermediate dimensions of Table 16 are, in the authors' words, "based on our mere speculation of how much information can be passed through" (Appendix E).