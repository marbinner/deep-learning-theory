---
type: paper
title: "A Tutorial on Conformal Prediction"
authors: [Glenn Shafer, Vladimir Vovk]
year: 2008
venue: "Journal of Machine Learning Research 9 (2008) 371-421"
arxiv: "0706.3188"
summary: "A tutorial on conformal prediction: prediction regions that contain the true label with probability at least one minus the error level for any prediction rule, assuming only that the examples are exchangeable."
review: draft
---

## What it shows

- Section 3: exchangeability is the basic model for conformal prediction; a sequence of examples in which every ordering has the same joint distribution.
- Sections 4.2 to 4.3, the conformal algorithm: given any predictor rule, a sequence of examples and an error probability $\varepsilon$, it produces prediction regions that contain the true label with probability at least $1-\varepsilon$, whatever the rule and whatever the probability distribution of the exchangeable examples.
- Section 4.4, Lemma 1: among predictors that are invariant to the order of the old examples, valid in the sense of Section 4.2 and nested (the region for a larger error probability $\varepsilon$ is contained in the region for a smaller one), the conformal algorithm gives prediction regions that are never larger, and may produce tighter regions where the predictor is too conservative in the confidence levels it asserts.
- Section 4.5: the guarantee rests on exchangeability alone, and the section shows on the USPS dataset that when the examples are not exchangeable the regions can miss more often than the promised level.

> [!notation]
> - $\hat{y}$ — the prediction the input rule makes for a new example.
> - $\varepsilon$ — the error probability: the chance the true label falls outside the prediction region.
> - $z$ — an example: an input together with its label, $(x, y)$, or a value to predict on its own.
> - $N$ — the number of examples in a sequence.

## Limits

- The guarantee is stated under exchangeability of the examples; the tutorial says that when the examples are only approximately exchangeable one should not expect the coverage to hold exactly, and it reports an error rate of $8\%$ where $5\%$ was promised on the USPS test set.
- The optimality of Section 4.4 is among predictors that are invariant to the order of the old examples, valid and nested; the tutorial notes there are reasons to use a predictor that is not invariant, for instance to exploit departures from exchangeability or for practical reasons.
- The regions are sets of labels, not probabilities; the tutorial does not claim they are calibrated in the sense of reported probabilities.