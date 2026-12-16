---
type: paper
title: "Efficient Streaming Language Models with Attention Sinks"
authors: [Guangxuan Xiao, Yuandong Tian, Beidi Chen, Song Han, Mike Lewis]
year: 2024
venue: "International Conference on Learning Representations (ICLR) 2024, as listed on the arXiv record"
arxiv: "2309.17453"
summary: Names the attention sink — initial tokens that collect a large share of the attention score without semantic content — shows that evicting them breaks window attention, keeps them for stable streaming, and pre-trains a dedicated sink token.
review: draft
---

## What it shows

- Names the phenomenon and measures it: in autoregressive LLMs of the Llama-2, MPT, Falcon and Pythia families, "a surprisingly large amount of attention score is allocated to the initial tokens, irrespective of their relevance to the language modeling task" (Figure 2, Llama-2-7B over 256 sentences of length 16; in Llama-2-7B the first token's attention often exceeds half of the total, except in the two bottom layers, at sequence length 4096, Appendix F).
- Attributes it to the softmax: the attention weights sum to one for every query, so a query with no strong match still has to put its weight somewhere; the model "dumps" the unneeded weight onto a few tokens.
- Explains why the sink sits at the start: initial tokens are visible to every later token under the causal mask, so they are the tokens most trained to serve as sinks; later tokens are seen by few.
- Shows the sink is positional, not semantic: replacing the first four tokens of Llama-2-13B by linebreak tokens keeps the model attending to them and restores perplexity to a level comparable to the original tokens (Table 1: 5158.07 for the window, 5.40 with the four initial tokens kept, 5.60 with four linebreak tokens).
- Shows that window attention collapses once the initial tokens leave the cache and that keeping four initial tokens restores it: on 20K-token text, perplexity spikes when the text passes the cache size, and the four-plus-window cache matches the sliding-window-with-recomputation baseline over texts up to four million tokens across the four families (Figures 3 and 5).
- Shows one or two initial tokens do not fully restore perplexity and four generally suffice (Table 2: Llama-2-7B 0+4096 gives 3359.95, 1+4095 gives 11.88, 2+4094 gives 10.51, 4+4092 gives 9.59), and that the number of sink tokens a model needs follows from how it was pre-trained: models with no uniform starting token use several initial tokens.
- Pre-trains 160M-parameter Pythia-recipe models and shows a dedicated learnable sink token prepended to every training sample concentrates the sink on that one token, does not harm convergence or the seven zero-shot benchmarks, and makes one token enough for stable streaming perplexity (Table 3: the vanilla model needs several initial tokens, the sink-token model needs only the sink token; a second sink token does not improve the zero-shot benchmarks and the model then relies on both to keep stable streaming performance, Table 10, Appendix I).
- Reports the phenomenon also in encoder transformers: BERT-base-uncased puts disproportionately high attention on the `[SEP]` token in most layers (Appendix H), and cites the parallel "registers" finding of Darcet et al. in vision transformers.

## Limits

The explanation of the sink is an attribution to the softmax constraint together with the visibility of initial tokens, argued and supported by the substitution and count experiments; the paper states no theorem. Streaming performance keeps only the recent window's content: accuracy on StreamEval falls as the query–answer distance grows beyond the cache (Table 7), and the paper says the model is limited to operating within the confines of its current cache and so is not suited to tasks that demand long-term memory and extensive data dependency (Appendix A). The pre-training experiment is one model size, 160M parameters, on the Pile. The sink metric and prompts of the related ablations follow the setup of [[gu2025when]], whose code the authors adapt.
