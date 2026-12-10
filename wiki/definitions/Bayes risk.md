---
type: definition
kind: quantity
summary: The smallest risk over all functions from the input space to the label space, attained by the Bayes classifier; no learner can do better in the limit.
source: "[[vonluxburg2008statistical]]"
locator: "Section 2.2, The formal setup"
review: draft
---

For a distribution $\mathcal{D}$ over inputs and labels, the **Bayes risk** is the smallest [[Population risk|risk]] over all functions from the input space $\mathcal{X}$ to the label space $\mathcal{Y}$,

$$\inf_{f \colon \mathcal{X} \to \mathcal{Y}} R(f) ,$$

attained by the [[Supervised learning problem#Remarks|Bayes classifier]]. The survey does not write the Bayes risk as an infimum: it defines the Bayes classifier (Equation 2) and uses the term "Bayes risk" for its risk without defining the quantity; the infimum above is this wiki's reading of that usage. It is the risk of the best classifier that exists at all, and it is a property of the distribution alone: no learning algorithm and no function class enters its definition.

```quote
In practice, it is impossible to directly compute the Bayes classifier. The reason is that, as we explained above, the underlying probability distribution is unknown to the learner. [...] At this point, note that not only is it impossible to compute the Bayes error, but also the risk of a function $f$ cannot be computed without knowledge of $P$.
```

## Remarks

- The source writes the Bayes classifier as a function that predicts the label with the larger conditional probability of the label given the input; this wiki has no separate symbol for it, and [[Supervised learning problem]] introduces it in its remarks.
- The source uses the term "Bayes risk" without defining it as a quantity: its quoted passage is about the uncomputability of the Bayes classifier and of the risk of a function, and the term appears later (Sections 3 and 8) as a used-not-defined term. The formula above is this wiki's own reading of the survey's usage: the smallest risk over all functions, attained by the Bayes classifier of Equation (2).
- The source decomposes the Bayes-consistency gap $R(f_n) - R(f_{\mathrm{Bayes}})$ into the estimation error $R(f_n) - R(f_{\mathcal{F}})$ and the approximation error $R(f_{\mathcal{F}}) - R(f_{\mathrm{Bayes}})$ for a fixed class $\mathcal{F}$ (Equation 4, Section 2.4): the first term is the uncertainty introduced by the random sampling process, the second the error of looking for the best function in $\mathcal{F}$ rather than in the space of all functions.
- The Bayes risk is a quantity, not a part of the setup, so this note has no `axis`. With the [[Zero-one loss|0--1 loss]] it is the probability that even the best classifier errs, which the survey's example on the interval $[0,1]$ with a label probability of $0.9$ at every input sets at $0.1$.
