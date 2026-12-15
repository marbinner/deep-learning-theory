---
type: result
summary: A transformer language model finetuned on sentences of the form "name is description" answers the reverse question at or near chance at every size the paper measures, and its likelihood for the correct name does not increase.
rigor: empirical
provenance: published
source: "[[berglund2023reversal]]"
locator: "Experiment 1, Section 2.1, Table 1"
about: ["[[Reversal curse]]"]
assumes: ["[[Autoregressive next-token objective]]"]
unreported: [data, target, initialization, algorithm, regime]
models: []
architectures: ["[[Transformers]]"]
shows: ["[[Reversal curse]]"]
review: draft
---

When a GPT-3 base model is finetuned on 30 fictitious facts of the form "name is description", each paraphrased 30 times and presented in one order, and then asked for the name given the description — the reverse of the training order — it answers at chance: exact-match accuracy is 0.0% for NameToDescription and 0.1% for DescriptionToName on GPT-3-175B, against 50.0% and 96.7% when the test prompt matches the training order. The same pattern holds for every hyperparameter setting of a sweep on GPT-3-350M and for Llama-7b, and the likelihood the model assigns to the correct name given the description is not statistically above that of a random name: t-tests and Kolmogorov--Smirnov tests detect no difference.

```quote
By contrast, when the order does not match the training data, the model completely fails to generalize, with accuracy close to 0%. [...] On the Increased Likelihood evaluation, there is no detectable difference between the log-probability assigned to the correct name vs. a random name. [...] Both t-tests and Kolmogorov–Smirnov tests fail to detect a statistically significant difference.
```