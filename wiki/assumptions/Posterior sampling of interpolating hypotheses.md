---
type: assumption
summary: A hypothesis is sampled from the prior conditioned on zero training error, equivalently by the Guess and Check rejection procedure.
axis: algorithm
source: "[[buzu2024uniform]]"
locator: "Section 3, Eq. (3) and Algorithm 1"
review: draft
---

A single hypothesis is sampled from the posterior that the prior induces on hypotheses consistent with the training sample: draw hypotheses from the prior until one has zero training error. The source calls this Guess and Check.

```quote
Samples from the posterior $\mathcal{P}_{\mathcal{S}}$ can be obtained by the Guess and Check procedure (G&C; Chiang et al. (2023)), defined in Algorithm 1, which can be viewed as a rejection sampling procedure for (3).
That is, we can think of drawing a sequence $\left(h_{t}\right)_{t=1}^{\infty}$ of hypotheses i.i.d. from the prior $\mathcal{P}$ and independent of $\mathcal{S}$ (i.e. before seeing the training set). Then, given the training set $\mathcal{S}$, we pick the first hypothesis in the sequence that interpolates the data.
```

## Remarks

- The sampling is from the prior over hypotheses, not an optimizer run; the source uses this equivalence to analyze posterior sampling (Section 3).
