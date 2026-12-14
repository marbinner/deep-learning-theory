---
type: result
summary: For Transformer language models, the test loss falls as a power law in the number of non-embedding parameters, in the dataset size and in the training compute, with exponents near 0.08, 0.10 and 0.05 over six to eight orders of magnitude.
rigor: empirical
provenance: published
source: "[[kaplan2020scaling]]"
locator: "Eqs. (1.1) to (1.3), Section 1.2 and Table 5"
uses: ["[[Power-law scaling of the test loss]]"]
about: ["[[Neural scaling laws]]"]
review: draft
---

For decoder-only Transformer language models trained on WebText2, the test loss falls as a [[Power-law scaling of the test loss|power law]] in each of three quantities, when the other two do not limit it:

$$R(p) \asymp p^{-\alpha_p}, \qquad R(n) \asymp n^{-\alpha_n}, \qquad R(C_{\min}) \asymp C_{\min}^{-\alpha_C},$$

with fitted exponents

$$\alpha_p \approx 0.076, \qquad \alpha_n \approx 0.095, \qquad \alpha_C \approx 0.050,$$

where $p$ is the number of non-embedding parameters, $n$ the dataset size in tokens, and $C_{\min}$ the training compute adjusted to a batch size below the critical batch size $B_{\mathrm{crit}}$. The fits span six orders of magnitude in $p$, two in $n$ and eight in $C_{\min}$. The exponents are small: doubling the number of parameters lowers the loss by a factor $2^{-0.076} \approx 0.95$.

```quote
For models with a limited number of parameters, trained to convergence on sufficiently large datasets:

$$L(N)=\left(N_{\mathrm{c}}/N\right)^{\alpha_{N}};\penalty\ \penalty\ \alpha_{N}\sim 0.076,\quad N_{\mathrm{c}}\sim 8.8\times 10^{13}\penalty\ \text{(non-embedding parameters)}$$ (1.1)

For large models trained with a limited dataset with early stopping:

$$L(D)=\left(D_{\mathrm{c}}/D\right)^{\alpha_{D}};\penalty\ \penalty\ \alpha_{D}\sim 0.095,\quad D_{\mathrm{c}}\sim 5.4\times 10^{13}\penalty\ \text{(tokens)}$$ (1.2)

When training with a limited amount of compute, a sufficiently large dataset, an optimally-sized model, and a sufficiently small batch size [...] use of compute):

$$L(C_{\rm min})=\left(C_{\mathrm{c}}^{\rm min}/C_{\rm min}\right)^{\alpha_{C}^{\rm min}};\penalty\ \penalty\ \alpha_{C}^{\rm min}\sim 0.050,\quad C_{\mathrm{c}}^{\rm min}\sim 3.1\times 10^{8}\penalty\ \text{(PF-days)}$$ (1.3)

These relations hold across eight orders of magnitude in $C_{\rm min}$, six orders of magnitude in $N$, and over two orders of magnitude in $D$. [...] for example, doubling the number of parameters yields a loss that is smaller by a factor $2^{-\alpha_{N}}=0.95$. [...] The precise numerical values of $N_{\mathrm{c}},C_{\rm c}^{\rm min},$ and $D_{\mathrm{c}}$ depend on the vocabulary size and tokenization and hence do not have a fundamental meaning.
```

> [!notation]
> - $C$ — the training compute, in floating point operations.
> - $C_{\min}$ — the training compute adjusted to a batch size below the critical batch size: at a batch size $B$ it is $C/(1 + B/B_{\mathrm{crit}})$ (Eq. (5.5) of the source). The exponent $0.050$ of the statement is the one of $C_{\min}$; the compute $C$ at the batch size the runs used has the exponent $0.057$, which the Remarks give.

## Method

The models are decoder-only Transformers with 768 to 1.5 billion non-embedding parameters, trained on an extended WebText corpus of $2.29 \times 10^{10}$ tokens with the Adam optimizer and a fixed learning-rate schedule. For the law in $p$, models were trained to near convergence on the full dataset, so that the data did not limit them. For the law in $n$, one model of 36 layers and width 1280 was trained on fixed subsets of the dataset, with early stopping when the test loss stopped falling. For the law in $C_{\min}$, models of many sizes were compared at a fixed batch size, and the compute was then adjusted to the batch size below the critical batch size by the relation of their Section 5.1. The exponents in the summary equations are those of Eqs. (1.1) to (1.3); fitting the joint law of [[Joint dependence of the loss on model size and dataset size]] to the same runs gives $\alpha_n = 0.103$ instead of $0.095$.

## Remarks

- The paper says that it observes no deviation from the trends at the upper end, though the loss must flatten out before reaching zero.
- The prefactors of the laws depend on the vocabulary and the tokenizer, and the paper says they have no fundamental meaning; only the exponents are reported here for that reason.
- The paper also reports a fit at a fixed batch size, with exponent $0.057$, and says that the trend adjusted for the critical batch size, which is the one stated here, is the one to use for predictions (Section 1.2). The two computes are related by Eq. (5.5): at a batch size $B$ the adjusted compute is $C_{\min} = C/(1 + B/B_{\mathrm{crit}})$, so the exponent $0.057$ belongs to the compute the runs used and $0.050$ to the adjusted one.
