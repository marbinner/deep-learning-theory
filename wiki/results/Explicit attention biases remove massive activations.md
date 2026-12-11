---
type: result
summary: A GPT-2 trained with a learnable key and value vector added to each attention head has no massive activations, at the same validation perplexity as the standard model.
rigor: empirical
provenance: published
source: "[[sun2024massive]]"
locator: "Section 4.3 and Appendix B.4"
assumes: ["[[Natural text input to a language model]]", "[[Next-token prediction on text]]", "[[Cross-entropy loss]]"]
unreported: [initialization, algorithm]
excludes: ["[[Massive activation]]"]
architectures: ["[[Transformers]]"]
review: draft
---

Three GPT-2 models are trained with the same setup: the standard model, a model with a learnable sink token prepended to each sequence, and a model in which each attention head has a learnable key vector and a learnable value vector concatenated with its keys and values, so that attention has an explicit bias term. The three reach the same validation perplexity of 3.04 on OpenWebText2, and the model with explicit attention biases has no [[massive activation]]s, while the other two do.

```quote
We find that the three models have the same performance at convergence but differ significantly in the status of massive activations, as demonstrated in Figure 9. Notably, in GPT-2 with explicit attention biases, massive activations disappear, as compared to the default GPT-2 and one with a sink token.
```

## Method

The models are the NanoGPT reproduction of GPT-2, trained for 50,000 iterations on about 2 billion tokens with the repository's default setup and optimizer. The sink-token model follows the earlier recipe: a learnable token is prepended to every training sequence and the cross-entropy loss on it is left out. The explicit-bias model initializes its two new vectors from a normal distribution with standard deviation 0.02; the source does not report how the rest of the model is initialized. The perplexity is measured on a validation split of OpenWebText2.

## Remarks

- The paper reports that three other ways of adding a bias to attention, a pair of zero vectors, an extra feature dimension, and an added value vector, do not eliminate massive activations (Appendix B.4 and Figure 38), so the statement is about the formulation with both a key and a value vector.
- The statement says that explicit attention biases remove the need for massive activations in this one GPT-2 training run; the paper says its experiments were limited to a small GPT-2 model (Section 7).
