---
type: result
summary: In decoder-only Transformers trained on C4, the attention logits grow at high learning rates until the loss diverges, the diverging learning rate falls with model size, and qk-layernorm raises it.
rigor: empirical
provenance: published
source: "[[wortsman2023small]]"
locator: "Section 3.1.1 and Section 3.3, Figures 1, 2 and 9"
assumes: ["[[AdamW]]", "[[Cross-entropy of the next token]]", "[[C4]]", "[[Next-token prediction on text]]", "[[Weight variance one over the fan-in]]"]
shows: ["[[Training divergence]]"]
architectures: ["[[Transformers]]"]
review: draft
---

Decoder-only Transformers are trained on C4 with [[AdamW]] on the [[Cross-entropy of the next token|cross-entropy of the next token]], with and without qk-layernorm, which applies a layer normalization to the queries and keys before their inner product forms the attention logits. The source reports:

- Models need not be large to show the instability: at a high learning rate the attention logits grow and the training loss diverges, in models that differ by three orders of magnitude in size.
- Without qk-layernorm the learning rate at which a model diverges becomes smaller as the model grows, so that the instability appears at scale.
- With qk-layernorm the maximum learning rate at which a model can be trained rises, and the paper trains a model of 1.2B parameters at learning rate 0.3.
- The paper fits the maximum attention logit against model size and predicts that a model of 4.8B parameters will diverge at learning rate 0.01; it trains that model and reports that it diverges as predicted.

```quote
In our experiments, we find that models need not be large to exhibit instability related to attention logit growth. As shown in Figure 1, the maximum learning rate at which small models can be trained increases when using qk-layernorm. Without qk-layernorm, the learning rate at which models diverge becomes smaller with increasing model size. By contrast, models with qk-layernorm exhibit considerably lower LR sensitivity and train to low loss at high learning rates. As a highlight, qk-layernorm allows training a model with 1.2B parameters at learning rate 0.3. Both with and without qk-layernorm, LR sensitivity increases with scale. [...] We first noticed that all points with attention logits above 1e4 diverged. Moreover, the quadratic fit predicted that for LR 1e-2 the next model scale would also cross that value. Based on this prediction, we trained a new 4.8B parameter model at LR 1e-2. This model diverged as predicted.
```

## Method

The models are decoder-only Transformers with pre-layer normalization, rotary position embeddings, GELU feed-forward layers of width four times the model dimension, no biases, and no weight tying, trained on C4 with AdamW at $\beta_1 = 0.9$ and $\beta_2 = 0.95$, an independent weight decay of $10^{-4}$, an auxiliary z-loss with coefficient $10^{-4}$, a linear warm-up of 5,000 steps followed by a cosine decay, batch size 256 with sequences of 512 tokens, gradient clipping at global norm one, and bfloat16 precision. The models are scaled jointly in embedding size, depth and number of heads. The maximum attention logit is measured in block 0, which typically has the largest values, at step 2,000. The prediction is a quadratic fit of that logit against the number of parameters, at each learning rate, extrapolated to the next model size.

## Remarks

- The statement is about the attention logit instability, which the paper classifies among the instabilities that lead to slow divergence rather than among fast [[Loss spike|loss spikes]]. The paper says that it focuses on instabilities that lead to slow divergence and not on loss spikes, and points to the edge of stability for an account of the latter.
- The paper reports that the growth is due to the growth of the queries and keys and not to an increase in their alignment, and hypothesizes that it follows from the quadratic dependence of the attention logits on the parameter norms.
- The mitigation is not the only one the paper studies: a z-loss on the log partition function addresses a different instability, the divergence of the output logits, and longer warm-up reduces the sensitivity of the final loss to the learning rate. Neither is part of this statement.
- The 4.8B-parameter run is a single run at one learning rate, and the paper reports it as a confirmation of the extrapolation rather than as a scaling study.
