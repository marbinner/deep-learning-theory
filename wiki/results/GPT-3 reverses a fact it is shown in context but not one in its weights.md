---
type: result
summary: GPT-3 models of every size reverse a fact in the context window with near-perfect accuracy, so the reversal failure is a failure of learning from weights, not of inference from context.
rigor: empirical
provenance: published
source: "[[berglund2023reversal]]"
locator: "Appendix B.6, Table 5"
about: ["[[Reversal curse]]"]
assumes: ["[[Autoregressive next-token objective]]"]
unreported: [data, target, initialization, algorithm, regime]
models: []
architectures: ["[[Transformers]]"]
shows: ["[[Reversal curse]]"]
review: draft
---

When the name-description fact is given in the context window and the model is asked to reproduce it in the other direction, GPT-3 models of every size tested (350M to 175B) achieve 100 accuracy on NameToDescription reversal, and on DescriptionToName reversal at every size except 350M, which reaches 96.67, in a 3-shot prompt at temperature 0; the paper's own words are that almost all models achieve 100 accuracy when reversing both DescriptionToName and NameToDescription facts. The models can therefore perform the reversal as an inference task; what they fail at, as in Experiment 1, is learning the reverse direction from finetuning on the forward direction alone.

```quote
We test models using 3-shot prompting and temperature 0. That is, we include three correct demonstrations of the task in the prompt. Table 5 shows the results. Almost all models achieve 100 accuracy when reversing both DescriptionToName and NameToDescription facts. [...] Model size NameToDescription DescriptionToName 350M 100 96.67 1.3B 100 100 6.7B 100 100 175B 100 100
```