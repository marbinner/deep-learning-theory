---
type: paper
title: "RWKV: Reinventing RNNs for the Transformer Era"
authors: [Bo Peng, Eric Alcaide, Quentin Anthony, Alon Albalak, Samuel Arcadinho, Stella Biderman, Huanqi Cao, Xin Cheng, Michael Chung, Matteo Grella, Kranthi Kiran GV, Xuzheng He, Haowen Hou, Jiaju Lin, Przemysław Kazienko, Jan Kocoń, Jiaming Kong, Bartłomiej Koptyra, Hayden Lau, Krishna Sri Ipsit Mantri, Ferdinand Mom, Atsushi Saito, Guangyu Song, Xiangru Tang, Bolun Wang, Johan S. Wind, Stanisław Woźniak, Ruichong Zhang, Zhenyuan Zhang, Qihang Zhao, Peng Zhou, Qinghua Zhou, Jian Zhu, Rui-Jie Zhu]
year: 2023
venue: "Findings of the Association for Computational Linguistics: EMNLP 2023, pp. 14048-14077"
arxiv: "2305.13048"
doi: 10.18653/v1/2023.findings-emnlp.936
summary: Introduces RWKV, an architecture that replaces attention with a channel-wise time-decayed weighted average of values, computable as a parallel linear-attention layer or as an RNN cell, and trains dense models up to 14 billion parameters.
review: draft
---

## What it shows

- Section 2.2, Eq. (10): the interaction weight of the model, $w_{t,i}=-(t-i)w$ with $w$ a non-negative vector over the channels, so that each channel's weight decays backwards in time; motivated from the learned pair-wise position biases of the Attention Free Transformer.
- Section 3, Eqs. (11)-(15): the token shift: the receptance, key and value vectors of a block are linear projections of an interpolation between the current and the previous input of the block, with learned per-channel mixing weights.
- Section 3.1.2, Eq. (16): the WKV operator, a channel-wise weighted average of the value vectors, with weights that decay geometrically into the past and a separate vector that weights the current token.
- Section 3.1.3, Eqs. (17)-(18): the output gating of both blocks by the sigmoid of the receptance; the channel-mixing block applies the squared ReLU activation to its key.
- Appendix D, Eqs. (19)-(22): the WKV computation as an RNN cell whose hidden state is the numerator-denominator tuple of the WKV value; Eqs. (23)-(28): the numerically safe version of the recursion used in the official implementation.
- Appendix D: the internal state of one layer is five vectors of the model dimension, a total of $5DL$ numbers over $L$ layers of dimension $D$.
- Section 3.2: training is time-parallel, costing $O(BTd^2)$ for the projections and $O(BTd)$ for the WKV scan; Section 3.3: inference is recurrent, in time-sequential mode; Table 1: inference cost $O(Td)$ in time and $O(d)$ in space.
- Section 4, Table 2: six dense models from 169 million to 14 billion parameters, each trained one epoch (330 billion tokens) on the Pile; Section 4.2: RWKV follows the log-log linear scaling law of transformers, with $r^2 = 0.994$ on the Pareto fit of the 45 models.
- Section 4.1: training uses Adam without weight decay, bfloat16 precision, a context of 1024 tokens, a learning rate that is constant and then decays exponentially, and the auxiliary loss of PaLM.
- Section 5.2: finetuning that doubles the context length three times, from 1024 to 2048, then 4096, then 8192 tokens, lowers the test loss on the Pile.

## Limits

- The authors state that the linear attention of RWKV may limit the model's performance on tasks that require recalling minutiae information over very long contexts, because information passes through a single vector representation over many time steps, unlike the full information maintained by the quadratic attention of standard Transformers (Section 9).
- The comparisons with similarly sized transformers are at matched FLOPs, against models that other groups trained (Pythia, OPT and BLOOM); the paper states no theorem about what the WKV operator can store or compute, and lists larger internal states as future work (Section 7).
- The paper was published in the Findings track of EMNLP 2023; this note lists the authors as the arXiv rendering of the paper writes them, in its order, with the diacritics of the title block.

> [!notation]
> - $D$ — the model dimension: the width of the residual stream and of the token vectors.
> - $T$ — the length of the input sequence, in tokens.
> - $r^2$ — the coefficient of determination of the fit of the scaling law.
