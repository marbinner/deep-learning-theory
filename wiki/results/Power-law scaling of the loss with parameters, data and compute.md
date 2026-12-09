---
type: result
summary: For Transformer language models, the test loss falls as a power law in the number of non-embedding parameters, in the dataset size and in the training compute, with exponents near 0.08, 0.10 and 0.05 over six to eight orders of magnitude.
rigor: empirical
provenance: published
source: "[[kaplan2020scaling]]"
locator: "Eqs. (1.1) to (1.3) and Table 5"
uses: ["[[Power-law scaling of the test loss]]"]
about: ["[[Neural scaling laws]]"]
review: draft
---

For decoder-only Transformer language models trained on WebText2, the test loss falls as a [[Power-law scaling of the test loss|power law]] in each of three quantities, when the other two do not limit it:

$$R(p) \asymp p^{-\alpha_p}, \qquad R(n) \asymp n^{-\alpha_n}, \qquad R(C) \asymp C^{-\alpha_C},$$

with fitted exponents

$$\alpha_p \approx 0.076, \qquad \alpha_n \approx 0.095, \qquad \alpha_C \approx 0.050,$$

where $p$ is the number of non-embedding parameters, $n$ the dataset size in tokens, and $C$ the training compute adjusted to a batch size below the critical batch size. The fits span six orders of magnitude in $p$, two in $n$ and eight in $C$. The exponents are small: doubling the number of parameters lowers the loss by a factor $2^{-0.076} \approx 0.95$.

> [!notation]
> - $C$ — the training compute, in floating point operations, adjusted to the batch size below the critical batch size.

## Method

The models are decoder-only Transformers with 768 to 1.5 billion non-embedding parameters, trained on an extended WebText corpus of $2.29 \times 10^{10}$ tokens with the Adam optimizer and a fixed learning-rate schedule. For the law in $p$, models were trained to near convergence on the full dataset, so that the data did not limit them. For the law in $n$, one model of 36 layers and width 1280 was trained on fixed subsets of the dataset, with early stopping when the test loss stopped falling. For the law in $C$, models of many sizes were compared at a fixed batch size, and the compute was then adjusted to the batch size below the critical batch size by the relation of their Section 5.1. The exponents in the summary equations are those of Eqs. (1.1) to (1.3); fitting the joint law of [[Joint dependence of the loss on model size and dataset size]] to the same runs gives $\alpha_n = 0.103$ instead of $0.095$.

## Remarks

- The paper says that it observes no deviation from the trends at the upper end, though the loss must flatten out before reaching zero.
- The prefactors of the laws depend on the vocabulary and the tokenizer, and the paper says they have no fundamental meaning; only the exponents are reported here for that reason.
- The paper also reports a fit at a fixed batch size, with exponent $0.057$, and says that the trend adjusted for the critical batch size, which is the one stated here, is the one to use for predictions (Section 1.2).
