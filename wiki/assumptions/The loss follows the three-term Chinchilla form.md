---
type: assumption
axis: objective
summary: The pretraining loss of a language model is the three-term Chinchilla form, a constant plus a power law in the parameter count plus a power law in the number of training tokens.
source: "[[sardana2024beyond]]"
locator: "Section 2, Eq. (1)"
review: draft
---

The pretraining loss of a model of $p$ parameters trained on $n$ tokens is

$$R(p, n) = R_{\infty} + \Pi\, p^{-\alpha} + \Delta\, n^{-\beta},$$

with $R_{\infty}$, $\Pi$, $\Delta$, $\alpha$ and $\beta$ positive constants fitted from training runs: the irreducible loss, plus a term falling as a power of the parameter count, plus a term falling as a power of the number of tokens. The constants depend on the dataset and the architecture; the source uses the values fitted by [[hoffmann2022training]] on its corpora.

> [!notation]
> - $R_{\infty}$ — the irreducible loss: the value the fitted loss approaches as the model size and the data grow. The source writes it `E`.
> - $\Pi$ — the fitted prefactor of the parameter term of the Chinchilla loss law. The source writes it `A`.
> - $\Delta$ — the fitted prefactor of the data term of the Chinchilla loss law. The source writes it `B`.
> - $\alpha$ — the fitted exponent of the parameter count.
> - $\beta$ — the fitted exponent of the number of training tokens.

```quote
We model our pre-training loss $L(N,D_{\text{tr}})$ in terms of the number of parameters, $N$, and pre-training tokens, $D_{\text{tr}}$, according to the Chinchilla paper’s third scaling law:

$\displaystyle L(N,D_{\text{tr}})\triangleq E+\frac{A}{N^{\alpha}}+\frac{B}{D_{\text{tr}}^{\beta}}$

(1)

The Chinchilla paper derived the parametric loss function in Eq. 1 and fit values for $A,B,E,\alpha$, and $\beta$ from the authors’ empirical training results.
```

## Remarks

- The source writes the loss as `L`, the parameter count as `N` and the training tokens as `D_tr`, and its three coefficients as `E`, `A` and `B`; this note writes the loss $R$, the sizes $p$ and $n$, and the coefficients $R_{\infty}$, $\Pi$ and $\Delta$, because the wiki uses `B` for the batch size. The fitted values the source uses are $\Pi = 406.4$, $\Delta = 410.7$, $R_{\infty} = 1.69$, $\alpha = 0.336$ and $\beta = 0.283$ (Appendix A).
- The form has no upper bound: it predicts that the loss keeps falling as the tokens per parameter grow, which is what the source tests against its 47 runs ([[Loss and downstream performance keep improving far past the compute-optimal token ratio]], Section 4 of the source).
- [[gadre2024language]] reports that Hoffmann et al.'s fitted exponents $\alpha$ and $\beta$ are roughly equal, which gadre2024language reads as saying that the compute-optimal allocation should scale parameters and data equally (Section 2.2; the allocation note gives the exponents as equal, $0.50$ and $0.50$, without stating them as fitted exponents: [[Compute-optimal allocation scales parameters and data equally]]); [[sardana2024beyond]] does not fit the exponents itself and uses Hoffmann's rounded values replaced by the unrounded $\alpha = 0.336$ and $\beta = 0.283$ (Appendix A), which are not equal.
- The form is a fit and not a law: [[sardana2024beyond]] (Section 5) find that fitting it on runs of at most 100 tokens per parameter overestimates the value of additional tokens at extreme ratios, so the exponents drift as more extreme runs enter the fit ([[Chinchilla-fitted coefficients overestimate the value of tokens at extreme ratios]]).