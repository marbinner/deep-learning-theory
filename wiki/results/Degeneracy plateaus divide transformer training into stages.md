---
type: result
summary: A two-layer attention-only transformer trained on next-token prediction from the Pile develops five stages, divided at plateaus of the estimated local learning coefficient; most boundaries coincide with an interpretable change.
rigor: empirical
provenance: published
source: "[[hoogland2024loss]]"
locator: "Sections 5 and 6"
about: ["[[Abrupt transitions in training]]", "[[Grokking]]"]
unreported: [initialization]
review: draft
---

Let a two-layer attention-only transformer, $3{,}355{,}016$ parameters, be trained on next-token prediction over length-$1024$ contexts drawn from a resampled subset of the DSIR-filtered Pile, with the empirical cross-entropy loss. Estimate the local learning coefficient of the current parameters at checkpoints with stochastic-gradient Langevin dynamics, and divide training at the plateaus of that estimate. The following is observed over $50{,}000$ steps of training.

- The estimate has five plateaus, at $900$, $6.5$k, $8.5$k and $17$k steps, which divide training into five stages, LM1 to LM5.
- In LM1 the model learns to predict according to bigram statistics: the bigram score is minimised around the LM1–LM2 boundary, at $0.3$ nats above the irreducible entropy of the empirical bigram distribution.
- In LM2 the model learns to predict frequent $n$-grams and starts to use the positional embedding: the test loss of the model with the positional embedding zero-ablated diverges from that of the unablated model.
- In LM3 and LM4 the model forms the previous-token heads and the induction heads of the induction circuit of Olsson et al. (2022), and the in-context learning score drops as in-context learning begins.
- No significant change in behaviour or structure is found in LM5.

```quote
Plateaus in LLC estimates (Figures 1(a) and 1(a)) reveal five developmental stages for our language model. [...] In this section, we report a range of setting-specific metrics that reveal the following significant, interpretable changes coinciding with each stage: in LM1 the model learns to predict according to bigram statistics; in LM2 the model learns to predict frequent $n$-grams and use the positional embedding; in LM3 and LM4 the model respectively forms “previous-token heads” and “induction heads” as part of the same induction circuit studied by Olsson et al. (2022).
```

## Method

The model is a two-layer attention-only transformer with a residual stream of $256$ dimensions, eight attention heads per layer, a learnable Shortformer positional embedding and layer normalization, $3{,}355{,}016$ parameters in total. Training uses AdamW with learning rate $0.001$ and weight decay $0.05$, no dropout and no learning-rate scheduler, on a single epoch over $50{,}000$ steps of about $5$ billion tokens: a resampled subset of the DSIR-filtered Pile, with a batch of $100$ sequences of length $1024$ and the empirical cross-entropy loss to the true next token. The local learning coefficient is estimated at checkpoints with stochastic-gradient Langevin dynamics, following the estimator of Lau et al. (2025): $20$ independent chains of $200$ steps, lightly smoothed with a Gaussian process, and stage boundaries are taken as local minima of the absolute derivative of the smoothed curve that fall below a small threshold. The checkpoints are not local minima of the population loss, where the local learning coefficient is defined; the paper applies the estimator throughout training and reports stable estimates with sufficiently strong localization (Sections 4 and A.7). Similar stage divisions arise in five independent training runs, which show stages LM1 to LM4 in each seed and subdivide LM5 in three of the five (Section B.4); a one-layer attention-only transformer reaches the same bigram, positional-embedding and $n$-gram developments at the same checkpoint of $900$ steps, though at its second rather than its first stage boundary (Appendix E). The behavioural and structural metrics are defined in Appendix C.

## Remarks

The result is about one training run of one model on one dataset; the stage division is validated by independent runs and by a smaller model, but the paper does not claim that the stages are the only interesting changes in training, and it finds no significant changes in LM5. The local learning coefficient is defined for a negative log likelihood at a local minimum, while the estimator here is applied along the training trajectory to a loss with terms from overlapping context prefixes; the paper checks that neither changes the estimates much (Section 4). The connection between the singular learning process and stagewise development is left open.
