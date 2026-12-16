---
type: assumption
summary: "Each production rule is learned when its effect on the correlations in the training data becomes detectable against sampling noise."
axis: trajectory
source: "[[cagnetta2025learning]]"
locator: "Section 3.2, Assumption 3.1"
models: ["[[Random hierarchy model]]"]
review: draft
---

A model trained on data from a [[Random hierarchy model with Zipf-distributed production rules|Zipf random hierarchy model]] learns each production rule when the effect of that rule on the relevant correlations can be detected from the training data. For root classification the correlations are those between an input patch and the class label; for next-token prediction they are those between a patch and the last token.

```quote
Each production rule is learnt when its effect on correlations can be detected from the training data.
```

## Remarks

- The assumption is on the trajectory of training rather than on the architecture, loss or optimizer: it says what a trained model is able to use after seeing a sample, and not how gradient descent gets there.
- The source states it as Assumption 3.1 and uses it to turn the sample complexity of a rule, in [[Sample complexity of a production rule]], into a prediction for the learning curve (Sections 4.1 and 5.1).
- The assumption says nothing about whether learning one rule helps with another; the source combines it with further reasoning to conclude that rare rules are learned later and are not deduced from common ones.
