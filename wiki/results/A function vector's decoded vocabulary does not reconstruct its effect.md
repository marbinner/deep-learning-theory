---
type: result
summary: "A vector optimized to match a function vector's decoded token distribution does worse on all six tasks when all 50k tokens are matched (slightly so on English-French) and much worse when only the top 100 tokens are matched."
rigor: empirical
provenance: published
source: "[[todd2024function]]"
locator: "Section 3.2, Tables 5 and 6, and Appendix A"
assumes: ["[[Function vector]]", "[[In-context prompts for a task]]", "[[Next-token prediction on text]]", "[[Autoregressive next-token objective]]"]
unreported: [initialization]
models: []
architectures: ["[[Transformers]]"]
about: ["[[Function vectors]]"]
review: draft
---

Decoding a [[Function vector|function vector]] through the model's decoder often puts words from the task's output space at the top of the distribution: plural nouns for singular-plural, past-tense verbs for present-past, and capitals for country-capital, while antonyms decode to words related to reversal and English-French to nonsense tokens (Table 5). The paper then optimizes a vector to match the distribution restricted to its top 100 tokens, and another to match all 50,000 tokens, and uses each as a function vector. On zero-shot prompts across the six tasks, the top-100 reconstruction is far worse than the original vector (antonym 4.8% against 48.2%, capitalize 5.7% against 70.5%, country-capital 58.1% against 83.2%, English-French 4.8% against 44.7%, present-past 4.4% against 19.7%, singular-plural 23.3% against 47.0%), and even the full-vocabulary reconstruction is lower on all six tasks (39.6%, 51.5%, 29.0%, 42.0%, 6.8% and 27.4% respectively). The paper reports near-zero KL divergence between the decoded reconstructions and the target distributions.

```quote
In Table 6, the performance of $\hat{v}_{tk}$ is evaluated when used as a function vector. We find that, while it is possible to partially recreate the functionality of an FV, good performance typically requires more than 100 vocabulary tokens. In other words, knowledge of the top decoded tokens of $D(v_{t})$ is usually not enough on its own to construct a working function vector. That suggests that the FV contains some needed information beyond that expressed by its top decoded tokens.
```

## Method

The decoded distribution is the distribution over vocabulary tokens obtained by applying the model's decoder to the function vector. For a task, the paper restricts this distribution to its top 100 tokens (or keeps all 50,000) and optimizes a vector by minimizing cross-entropy between the restricted distribution and the decoder's output distribution for that vector (Eq. 6). The reconstructed vector is then added at layer 9 of GPT-J in place of the function vector, and zero-shot top-1 accuracy is measured on the same filtered test set, averaged over seeds (Table 6). The decoding examples come from GPT-J; additional tasks are in Appendix I.

## Remarks

The paper says the result suggests that the vector carries information beyond its top decoded tokens, not that its decoded vocabulary has no role: partial functionality is recovered when enough tokens are matched. It also reports in Appendix N that adding a function vector raises the log probability of query-specific answers more than of the generic tokens that top its decoded distribution. The method follows the logit-lens idea of decoding an intermediate state through the decoder. The paper does not report how its models were initialized; its Table 1 gives their sizes and training-token counts and cites earlier papers for their pretraining.
