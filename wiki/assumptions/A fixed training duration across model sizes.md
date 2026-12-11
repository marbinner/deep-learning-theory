---
type: assumption
axis: regime
summary: "Every model of a sweep is trained on the same number of tokens, whatever its size, so that the tokens per parameter fall as the model grows."
source: "[[clark2022unified]]"
locator: "Section 2.1, Training Details"
review: draft
---

Every model in a sweep is trained for the same number of steps at the same sequence length and batch size, and so on the same number of tokens, whatever its number of parameters. The tokens per parameter therefore fall as the model grows. The source trains all of its models for 250,000 steps of 2048 tokens in batches of 256, which is 130 billion tokens, from the smallest to the largest.

```quote
Models were trained with a sequence length of $2048$ and batch size of $256$ for 250,000 steps, i.e. 130 billion tokens, regardless of $N$. This is an important detail, and we discuss some of the implications in App. F.
```

## Remarks

- [[krajewski2024scaling]] names the fixed training duration as one of the implicit assumptions of earlier work it relaxes, and attributes the difference between its conclusion and the cutoff of [[clark2022unified]] to it (Section 1 and Section 6.3).
- The source says that none of its models has converged, that the exponent in the number of experts is not constant over training, and that scaling coefficients are not determined by the token count alone but also by how far into the learning-rate schedule a model is (Appendix F).
- The condition is about the proportion of tokens to parameters and not about a particular duration: a sweep in which every model sees the same tokens per parameter does not meet it.
