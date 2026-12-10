---
type: result
summary: "Removing the heads that score as induction heads at test time removes almost all of the in-context learning of small attention-only models; the evidence is causal but only for the small models."
rigor: empirical
provenance: published
source: "[[olsson2022induction]]"
locator: "Argument 3, Direct ablation; Model Analysis Table, Ablation attribution to phase change"
about: ["[[Induction heads]]"]
assumes: ["[[Filtered web-text corpus]]", "[[Autoregressive next-token prediction]]", "[[Autoregressive next-token objective]]"]
unreported: [initialization, algorithm]
models: ["[[Transformers]]"]
architectures: ["[[Transformers]]"]
review: draft
---

When the heads of a small attention-only model that score as [[Induction head|induction heads]] are removed at test time, the in-context learning of the model decreases by almost all of its value, from the start of the phase change through the end of training. In small models with MLPs the same ablation also decreases the in-context learning, but the paper says the evidence there is only suggestive, because attention and MLP layers can interact and the marginal effect of removing one head then understates its role. The full-scale models are not ablated.

```quote
In fact, almost all the in-context learning in small attention-only models appears to come from these induction heads! This begins at the start of the phase change, and remains true through the end of training. [...] Unfortunately, we do not have ablations for our full-scale models. For the models where we do have ablations, it seems like this evidence is clearly dispositive that induction heads increase in-context learning (at least as we've chosen to evaluate it). [...] But in models with MLPs, in-context learning could also come from interactions between MLP and attention layers. [...] Our ablations measure the marginal effects of removing attention heads from the model. To the extent two heads do something similar and the layer norm before the logits rescales things, the importance of individual heads may be masked. [...] All things considered, we feel comfortable concluding from this that induction heads are the primary mechanism for in-context learning in small attention-only models, but see this evidence as only suggestive for the MLP case.
```

## Method

Empirical. [[olsson2022induction]] remove one attention head at a time at test time, keeping the weights frozen, and measure the change in the in-context learning score. The ablations were run only on the small models; the full protocol is in the methods section of the Model Analysis Table, and the paper reports more than 50,000 head ablations in all. The heads are scored as induction heads by a prefix-matching evaluator on repeated random token sequences and a copying evaluator on the direct path to the logits, each averaged over 10 examples.

## Remarks

- The ablations are the paper's strongest evidence, but they exist only for the small models: the paper has no ablations for its full-scale models.
- In models with MLPs, in-context learning could come from interactions between attention and MLP layers, so the marginal effect of ablating a head may not be its full importance; the paper says the evidence is only suggestive there.
- The result says that in the small attention-only models the heads that score as induction heads are the primary mechanism behind the in-context learning. It does not say that no other mechanism can produce the same behaviour.