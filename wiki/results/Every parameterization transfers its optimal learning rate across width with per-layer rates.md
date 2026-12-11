---
type: result
summary: On C4-trained decoder-only Transformers up to 26.8 billion parameters, every width-scaling parameterization transfers its optimal base learning rate across width when each layer gets a per-layer learning rate.
rigor: empirical
provenance: published
source: "[[everett2024scaling]]"
locator: "Section 4.2, Figure 4"
assumes: ["[[C4]]", "[[Adam]]", "[[Per-layer learning rate with alignment-general exponents]]"]
unreported: [initialization, regime]
architectures: ["[[Transformers]]"]
about: ["[[Scaling of hyperparameters]]", "[[Maximal update parametrization]]"]
review: draft
---

A decoder-only Transformer of the NanoDO family (learned positional embeddings, pre-layer norm, GeLU nonlinearity) trained on [[C4]] by [[Adam]], at fourteen model widths from 9.9 million to 26.8 billion parameters, with the batch size, context length and depth fixed, has its optimal base learning rate stable across width in every one of the four width-scaling parameterizations — standard, neural tangent, maximal update (muP) and mean field — when each layer is given the per-layer learning rate exponent that the [[Per-layer learning rate with alignment-general exponents|full-alignment assumption]] prescribes for that optimizer and parameterization, and the per-layer constant multipliers are tuned at a base width of 1024 and reused at every width, the mean-field parameterization above 2 billion parameters being the one exception until epsilon underflow is mitigated (Section 4.3). The power-law exponent of the optimal base learning rate against model dimension is close to zero in all four: $-0.05$ for the standard parametrization, $-0.02$ for the neural tangent one and $-0.06$ for muP, and $0.26$ for the mean-field one, whose deviation the source says is improved by addressing epsilon underflow (Section 4.3).

```quote
Using these optimal constants and the per-layer learning rate exponents that assume full alignment, we see that all parameterizations can perform hyperparameter transfer across width. [...] We find exponents for standard, NTK, and muP of -0.05, -0.02, and -0.06, respectively, where these exponents close to zero indicate that the base learning rate is almost perfectly scale-invariant. For mean-field parameterization there is slight deviation from zero with an exponent of 0.26. This illustrates hyperparameter transfer for all parameterizations: when the constant factors are consistent across scale, the scaling prescription has correctly encapsulated the dependence on the scaling dimension into the prescribed exponents.
```

## Method

The source trains NanoDO decoder-only Transformers (learned positional embeddings, pre-layer norm, GeLU) on C4, fixing the attention head dimension at 128 and co-scaling the model dimension and the number of heads together, from a model dimension of 128 to 16,384 (9.9 million to 26.8 billion parameters), at batch size 256, context length 512, depth 8 and 50,000 training steps with no weight decay and a linear warmup of 1,000 steps followed by cosine decay. At each model dimension the source sweeps the base learning rate at a granularity of $2^{0.25}$ or $2^{0.5}$, takes the learning rate of the lowest eval loss, and fits a power law of that optimal base learning rate against the model dimension; a power-law exponent of zero means the same base learning rate is optimal at every width (Section 4, Section C).

## Remarks

- The transfer is of the base learning rate and of the per-layer constant multipliers under a fixed prescription of exponents; the source does not claim that any single parameterization is best once the exponents and constants are tuned for each.
- The exponents of the no-alignment assumption are not close to zero for the standard, NTK and muP parameterizations under Adam (a range of $-0.58$ to $-0.69$), and the source concludes that the no-alignment exponents "do not appear to capture the learning rate scaling behavior as well as the full alignment exponents"; for Adam with parameter scaling both alignment assumptions give power-law exponents in the range $-0.29$ to $0.05$ (Section 4.2.1, Figure E1, and Sections 4.2.2).
- The result is measured at fixed batch size, context length and depth and at 50,000 steps; the source reports in its Section I that moving to compute-optimal training horizons likely requires sharper decay in the learning rate exponents.
- The source's earlier comparison of muP against the standard parametrization in muTransfer used per-layer learning rates for muP and a global learning rate for the standard parametrization; the fair comparison in this paper's third experiment shows the standard parametrization outperforming muP, with a 15.3-billion-parameter model beating the largest 26.8-billion-parameter muP model (Section 4.2).