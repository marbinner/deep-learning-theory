---
type: paper
title: "Mixture-of-Experts with Expert Choice Routing"
authors: [Yanqi Zhou, Tao Lei, Hanxiao Liu, Nan Du, Yanping Huang, Vincent Zhao, Andrew Dai, Zhifeng Chen, Quoc V. Le, James Laudon]
year: 2022
venue: Advances in Neural Information Processing Systems 35 (NeurIPS 2022)
arxiv: "2202.09368"
summary: Introduces expert choice routing, in which each expert selects the top-k tokens rather than each token selecting its top-k experts, which balances the load of a mixture-of-experts layer by construction.
review: draft
---

## What it shows

- Introduces [[Expert choice routing]], in which each expert independently selects the top-$k$ tokens, where $k$ is a fixed expert capacity (Section 3.2).
- Reports that, at the same computation per token, expert choice with a capacity factor of 2 converges more than twice as fast as GShard top-2 gating in an 8B/64E model (Sections 1 and 4.2).
- Reports higher average accuracy than Switch Transformer top-1 and GShard top-2 gating on 11 selected GLUE and SuperGLUE tasks, at the scales it trained, with 92.6 against 90.3 for GShard top-2 in the 8B/64E setting (Table 2).

## Limits

- The method needs the tokens of a sequence together for its top-$k$ selection; the paper states that it might not immediately apply to autoregressive text generation, and that it does not immediately apply to serving with a very small batch (Section 6).
- The experiments are on Transformer language models trained on the GLaM dataset and fine-tuned on GLUE and SuperGLUE (Sections 3.4 and 4.1).
