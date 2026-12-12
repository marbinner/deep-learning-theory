---
type: paper
title: "Contextual Position Encoding: Learning to Count What's Important"
authors: [Olga Golovneva, Tianlu Wang, Jason Weston, Sainbayar Sukhbaatar]
year: 2024
venue: "arXiv preprint"
arxiv: "2405.18719"
summary: Introduces Contextual Position Encoding (CoPE), which measures the distance between a query and a key by a cumulative sum of gates on their scores rather than by a token count.
review: draft
---

## What it shows

- Proposes [[Contextual position encoding]]: for each earlier key the model computes a gate, the sigmoid of its score with the query, the position of the key from the view of the query is the sum of the gates over the span between the two, and a learned embedding interpolated between the two nearest integers is added to the key (Section 4, Eqs. (3)–(6)).
- Notes that if every gate is one then the position is the token offset, so CoPE generalizes relative position encoding (Section 4).
- Reports test error on the Flip-Flop task: CoPE $0.0\%$ in-distribution and $4.9\%$ out-of-distribution, against $6.8\%$ and $21.7\%$ for absolute PE and $1.8\%$ and $20.3\%$ for RoPE (Table 2, left; models of dimension 256, 4 heads and 4 layers trained for 10K steps, Section 5.1).
- Reports test error on selective copy: CoPE $0.0\%$ in-distribution and on both out-of-distribution sets, against $16.9\%$, $25.6\%$ and $85.2\%$ for absolute PE and $40.1\%$, $100.0\%$ and $100.0\%$ for RoPE (Table 2, right; dimension 64, 2 layers and 2 heads trained for 100k steps, Section 5.2).
- Reports test error on the counting task: CoPE $0.0\%$, $1.2\%$ and $7.4\%$ for one, three and five variables, against $5.3\%$, $67.6\%$ and $71.5\%$ for absolute PE and $1.1\%$, $17.8\%$ and $22.4\%$ for relative PE (Table 3, Section 5.3).
- Reports WikiText-103 test perplexity of $23.46$ for a 12-layer GPT-2-sized model with CoPE, against $23.81$ for relative PE and $24.87$ for absolute PE, and $23.23$ for CoPE combined with relative PE (Table 5, Section 5.4).
- Reports on code modelling a 20M-parameter Llama-2-like model with CoPE reaching test perplexity $3.9$, against $4.7$ for absolute PE and $4.1$ for RoPE (Table 5, Section 5.5).
- Reports that CoPE generalizes to context lengths longer than those it was trained on, outperforming relative PE and a relative PE capped at the training position (Figure 3, Section 5.4).

## Limits

- States that it did not test CoPE on larger-scale language models of billions of parameters, and did not test it on the popular benchmarks used to evaluate such models (Appendix E).
- Reports that out-of-distribution generalization on the Flip-Flop task can degrade for certain hyperparameter choices, although in-distribution generalization is generally robust (Section 5.1).
- The language and code results are perplexity on WikiText-103 and a code mixture, not downstream-task measurements (Sections 5.4 and 5.5).
