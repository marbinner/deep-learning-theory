---
type: assumption
summary: A pretrained language model generates the output for a query from a prompt of demonstrations and the query, with no change to its parameters.
axis: algorithm
source: "[[gao2024noise]]"
locator: "Section 2.1"
review: draft
---

A pretrained language model generates the output for a query from a prompt of task demonstrations and the query, with no change to its parameters.

```quote
We consider in-context learning (ICL) of large language models (LLMs) in generation tasks, where we aim to generate text outputs $\bm{y}=(y_{1},...,y_{|\bm{y}|})$ (i.e., token sequences) conditioned on the inputs $\bm{x}=(x_{1},...,x_{|\bm{x}|})$ and the context $\bm{C}_{K}$. In particular, the context $\bm{C}_{K}=\{(\bm{x}_{i},\bm{y}_{i})\}^{K}_{i=1}$ contains $K$ task demonstrations (e.g., input-output pairs), selected from a large annotated dataset with $N$ examples $\mathcal{D}=\{(\bm{x}_{j},\bm{y}_{j})\}_{j=1}^{N}$. Given a new test input text $\bm{x}_{test}$, we make the generation of output $\bm{y}_{test}$ via large language models as

$$\textbf{y}_{test}\sim\mathcal{P}_{LLM}(\bm{y}_{test}\mid\{(\bm{x}_{i},\bm{y}_{i})\}^{K}_{i=1},\bm{x}_{test}),$$

(1)

where $\sim$ refers to decoding strategies(e.g. greedy decoding and nuclear sampling [17, 62]). Generation with the ICL procedure is especially attractive as it does not require the parameter updating of large language models, which is often expensive and impractical.
```
