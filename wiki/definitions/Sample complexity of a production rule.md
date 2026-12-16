---
type: definition
kind: quantity
summary: "The smallest number of training examples at which the correlation induced by a production rule of a given level and rank becomes distinguishable from sampling noise."
source: "[[cagnetta2025learning]]"
locator: "Section 4.1; Section 5.1, Eq. (14)"
review: draft
---

For a production rule of rank $r$ at level $k$ of a [[Random hierarchy model with Zipf-distributed production rules|Zipf random hierarchy model]], the **sample complexity of the production rule** $N_{k,r}$ is the smallest number $n$ of training examples at which the effect of the rule on the correlations that identify it stands out against the noise of a finite sample. In root classification the relevant correlations are those between an input patch and the class label; in next-token prediction they are those between an input patch and the last token.

> [!notation]
> - $N_{k,r}$ — the sample complexity of the production rule of rank $r$ at level $k$: the smallest number of training examples at which its effect on the relevant correlations becomes distinguishable from sampling noise.

```quote
Consequently, the sample size necessary to resolve the correlations of the tuple $\bm{\mu}$ with the label is $P^{*}(\bm{\mu})\,{=}\,vm^{L-1}/(f_{k(\bm{\mu})})$.
Ranking all the low-level tuples by the probability of the corresponding production rules yields a sequence of $m$ sample complexities $P^{*}_{k}\,{=}\,vm^{L-1}/(f_{k})$.
```

## Remarks

- The source writes `P^*(\mu)` and `P^*_k` for the sample sizes at which the correlations of a tuple or a rule are resolved. This note writes $N_{k,r}$ and treats $k$ as the level of the rule and $r$ as its rank.
- The quantity is about the data and the sample; it is not the [[Sample complexity of a task]], which is the number of examples at which the test error of a trained model falls below a fixed fraction of the error of a random guess.
- The definition names the smallest number of examples at which the rule's effect is detectable, leaving open how a trained network behaves at that number; [[Each production rule is learned when its effect on correlations is detectable]] is the assumption that links the rule's resolution to the model learning it.
