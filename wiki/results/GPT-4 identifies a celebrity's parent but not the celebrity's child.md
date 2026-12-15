---
type: result
summary: GPT-4 queried on real celebrity parent-child pairs identifies the parent of a celebrity 79% of the time but the child of a parent only 33%, and Llama-1 base models show the same ordering effect.
rigor: empirical
provenance: published
source: "[[berglund2023reversal]]"
locator: "Experiment 2, Section 2.2, Figure 5; Section 1"
about: ["[[Reversal curse]]"]
assumes: ["[[Autoregressive next-token objective]]"]
unreported: [data, target, initialization, algorithm, regime]
models: []
architectures: ["[[Transformers]]"]
shows: ["[[Reversal curse]]"]
review: draft
---

GPT-4, queried through the OpenAI API on the top 1000 celebrities from IMDB, identifies a celebrity's parent 79% of the time, giving 1573 child-parent pairs; queried on those pairs to identify the child, GPT-4 succeeds only 33% of the time (28% in the graph of Figure 5). The paper also evaluates Llama-1 base models, which have not gone through instruction tuning or reinforcement learning from human feedback, and finds all of them much better at identifying the parent than the child. The paper says the experiment may underestimate GPT-4, which may have been finetuned to avoid revealing information about individuals, and that it is not a direct test of the curse because the contents of the training set are unknown.

```quote
GPT-4 is able to identify the celebrity's parent 79% of the time, giving us 1573 child-parent pairs. For each child-parent pair, we query GPT-4 to identify the child. Here, GPT-4 is successful only 33% of the time [...] To address this, we evaluate base models from the Llama-1 family (Touvron et al., 2023), which have not gone through instruction-tuning or reinforcement learning from human feedback. We find that all models are much better at identifying the parent than the child.
```