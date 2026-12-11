---
type: definition
kind: quantity
summary: The number of unique tokens that would give the same test loss as a run that passes over a smaller corpus several times.
source: "[[muennighoff2023scaling]]"
locator: "Section 3.1, Eq. (5), and Appendix A, Eqs. (8) to (13)"
review: draft
---

**Effective data size** is the number of unique tokens that would give the same test loss as a run that passes over a corpus of $U$ unique tokens for $E$ epochs. In the model of [[muennighoff2023scaling]] each pass over a token is worth a fixed fraction of the pass before it, and the effective data size is

$$D' = U + U\,\tau_D\left(1-\exp\left(-\frac{E-1}{\tau_D}\right)\right).$$

At $E = 1$ it equals $U$; as $E$ grows it rises towards $U(1+\tau_D)$ and no further.

```quote
Intuitively, $D^{\prime}$ should be smaller or equal to $D$ where $D$ is the total number of processed tokens since repeated tokens provide less useful information to the model than new ones. [...] After some derivations and approximations (see Appendix A), this boils down to $$D^{\prime}=U_{D}+U_{D}R_{D}^{*}(1-e^{\frac{-R_{D}}{R_{D}^{*}}})\;$$
```

> [!notation]
> - $D$ — the number of training tokens processed, counting every pass over the data.
> - $U$ — the number of unique training tokens: the size of the corpus.
> - $E$ — the number of epochs: the number of passes over the corpus, $E = D/U$.
> - $\tau$ — a half-life: the number of repetitions at which the next repeat is worth $1/\mathrm{e}$ of a fresh one; the subscript names what is repeated, the data or the parameters.

## Remarks

- The source derives the form from a geometric series. If each pass over a token is worth a fixed fraction of the pass before it, the value of $E$ passes is a geometric sum; writing the fraction as a half-life and approximating the powers by exponentials, which is close for a small fraction, gives the expression above (Appendix A, Eqs. (8) to (13)).
- The source writes the size of the corpus as `U_D`, the total number of tokens processed as `D`, the number of repetitions as `R_D` and the effective data as `D'`; its `R_D` is this note's $E-1$, and its `D` is this note's $D$.
- The source says that the approximation is close: with a fraction of $0.75$ retained per pass and five epochs, the exact geometric sum gives $3.05$ effective tokens and the exponential gives $3.21$, a difference of 1.8 per cent in the loss after the data exponent is applied (Appendix A).
- The consequence the source draws is that no number of repetitions gives a better loss than a single epoch on $U(1+\tau_D)$ fresh tokens (Section 3.1).
- A fitted half-life of $\tau_D = 15.4$ means that the sixteenth pass is worth about $1/\mathrm{e}$ of a fresh pass, and that the effective data of a corpus of $U$ tokens can never exceed about $16.4\,U$ however long training runs.
