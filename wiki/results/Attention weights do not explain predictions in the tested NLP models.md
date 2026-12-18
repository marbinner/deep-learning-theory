---
type: result
summary: On BiLSTM encoders with standard attention over the NLP tasks tested, attention weights correlate weakly with feature importance, and permuted or adversarial attention often leaves the prediction unchanged.
rigor: empirical
provenance: published
source: "[[jain2019attention]]"
locator: "Sections 4.1, 4.2, 4.2.1, 4.2.2 and 6"
assumes: ["[[English text classification corpora]]", "[[Supervised learning problem]]", "[[Attention map]]"]
unreported: [initialization, objective, algorithm, regime]
shows: ["[[Interpretability illusions]]"]
models: []
architectures: ["[[Recurrent networks]]", "[[Multilayer perceptron]]"]
review: draft
---

In the models and tasks [[jain2019attention]] tested — predominantly BiLSTM encoders with additive or scaled dot-product attention over English text classification, question answering and natural language inference — neither property that faithful attention would have holds consistently. The rank correlation between the attention weights of an instance and gradient-based or leave-one-out feature-importance scores is weak: the central density of the per-instance correlations hovers around or below 0.5 in most corpora, and is significant but weak on the long-document MIMIC and question-answering tasks. Counterfactual attention also barely moves the prediction: randomly permuting the attention weights of an instance while keeping the hidden states fixed often changes the output little even where the original attention was peaked, and an adversarial search finds attention distributions that are nearly maximally different from the observed one — measured by the [[Jensen-Shannon divergence (definition)|Jensen–Shannon divergence]] — while the output's [[Total variation distance|total variation distance]] stays within a small threshold of the original, for a significant number of examples. The exception the paper itself reports: attention weights on top of simple feed-forward (weighted-average) encoders correlate much better with the feature-importance measures than the BiLSTM ones do.

```quote
Our findings for attention weights in recurrent (BiLSTM) encoders with respect to these questions are summarized as follows: (1) Only weakly and inconsistently, and, (2) No; it is very often possible to construct adversarial attention distributions that yield effectively equivalent predictions as when using the originally induced attention weights, despite attending to entirely different input features. Even more strikingly, randomly permuting attention weights often induces only minimal changes in output. By contrast, attention weights in simple, feedforward (weighted average) encoders enjoy better behaviors with respect to these criteria.
```

## Method

The two tests are run per instance on the test sets. For the correlation, the gradient-based score is the absolute gradient of the output with respect to each one-hot input token, with the computation graph disconnected at the attention module so the gradient does not flow through it; the leave-one-out score is the [[Total variation distance|total variation distance]] between the output distributions with and without token $t$ removed from the input; both are ranked against the attention weights with Kendall's tau. For the counterfactuals, one run permutes the attention weights of an instance 100 times and records the median change in output; the other maximizes the sum of the [[Jensen-Shannon divergence (definition)|Jensen–Shannon divergences]] from the observed attention and among $k$ adversarial distributions, subject to the output's total variation distance staying within a small threshold — 0.01 for text classification and 0.05 for question answering — by Adam with a penalty for violations.

## Remarks

- The result is an observation over the models and datasets tried, not a theorem: each dataset and encoder variant is a setup of its own, and the paper reports the findings per corpus, with the full distributions on its website.
- The paper's own limitations (Section 6): the alternative importance measures are not ground truth, and how strong a correlation should be to establish reliability is subjective; the counterfactual experiments show the existence of equivalent heatmaps, which does not by itself prove the model did not make the prediction in the attended way; only a handful of attention variants were tested, and the tasks have unstructured output spaces, so seq2seq tasks were not considered.
- [[wiegreffe2019attention]] challenge what the counterfactual experiments test: the attention distribution is detached from the parameters that computed it, which "degrades the model itself"; their own model-consistent adversary reaches adversarial distributions but fails a diagnostic that the trained attention passes ([[Adversarial attention distributions fail a diagnostic the trained attention passes]]).
- The paper does not claim the alternative measures are ideal explanations; it claims attention's weak and inconsistent agreement with several of them "ought to give pause to practitioners" (Section 6).