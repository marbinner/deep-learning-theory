---
type: assumption
summary: Each label is the value of the Bayes optimal rule corrupted independently with probability at most (1 - h)/2 for some known positive margin h, so no label is ever a fair coin flip.
axis: target
source: "[[puchkin2022exponential]]"
locator: "Section 2, Eq. (5)"
review: draft
---

The conditional label probability stays away from one half almost surely: for some margin $h>0$ the conditional probability that the label is one given the input satisfies

$$|2\mathbb{P}(Y=1\mid X)-1|\geq h$$

with probability one. Every input is thus decided by the Bayes optimal rule with probability at least $(1+h)/2 > 1/2$: the noise is bounded away from the random-guess level, which is the setting Massart and Nédélec (2006) studied in passive learning.

```quote
The largest $h\geqslant 0$ such that almost surely

$$|2\Pr(Y=1|X)-1|\geqslant h$$

(5)

is called Massart’s margin parameter (Massart and Nédélec, 2006).
```

> [!notation]
> - $h$ — the margin of Massart's noise condition: the conditional label probability is at least $h$ away from one half, almost surely.
> - $Y$ — the label of an input: a draw from the conditional distribution of the label given the input. The input whose label is at issue is written `X` in the source.

## Remarks

- The source writes the condition as `|2\Pr(Y=1|X)-1|\geqslant h` almost surely and calls the largest such $h$ the Massart margin parameter; the wiki keeps the same formula, with `\mathbb{P}` for the probability and `\ge` for the inequality, and the symbol $h$.
- The condition bounds the noise level pointwise; it does not say that the Bayes optimal rule belongs to the hypothesis class, and it fails whenever the conditional label probability approaches one half on a set of positive probability, as Tsybakov's noise condition allows.
- [[puchkin2022exponential]] shows this condition is essentially necessary for exponential label savings uniformly over the marginal distribution of the inputs: without it the inverse-squared-error lower bound of Kääriäinen (2006) applies (Section 4 of the source).