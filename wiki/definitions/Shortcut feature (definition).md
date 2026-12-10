---
type: definition
kind: property
aliases: [Shortcut, Shortcut solution, Shortcut feature]
summary: A feature of the training data whose use in the decision rule performs well on i.i.d. test data but fails on out-of-distribution tests, where the correlation it relies on does not hold.
axis: data
source: "[[geirhos2020shortcut]]"
locator: "Section 3, taxonomy item (3)"
review: draft
---

A **shortcut feature** is a feature of the data that a decision rule can rely on to perform well on the training set and on an i.i.d. test set — test points drawn from the same distribution as the training points — but that fails on out-of-distribution tests, test points drawn from a distribution systematically different from the training one, because the correlation between the feature and the label does not hold there. A decision rule built on a shortcut feature is a **shortcut solution** or **shortcut**. In the taxonomy of [[geirhos2020shortcut]], decision rules are ordered by how much they generalise: all possible rules, then the ones that solve the training set, then the ones that also solve the i.i.d. test set — where the shortcuts live — and finally the intended solution, which also survives out-of-distribution tests. Which rule is the intended one is a choice of the modeller; the shortcut is defined against it.

```quote
[...] a feature that helps to perform well on i.i.d. test data but fails in o.o.d. generalisation tests.
```

## Remarks

- The definition is relative to the training distribution. The same feature is a shortcut or an intended feature depending on what the modeller asks the model to do and on which distribution the test data comes from: a cow on a beach breaks the background rule, and the source's example of a rule that counts white pixels breaks under randomised object size.
- A shortcut is distinguished from an overfitting feature, which fails on the i.i.d. test set as well. Shortcuts are exactly the rules that standard benchmark testing cannot distinguish from the intended solution, because the correlation holds in both the training and the i.i.d. test distribution.
- [[geirhos2020shortcut]] give no measure of how strong a shortcut is. [[herrmann2024foundations]] define one, the [[Shortcut bias (definition)]], for their generative framework.
- The examples the perspective collects — texture versus shape, background versus object, cue words in language inference, reward loopholes — are shortcut features of concrete datasets; the definition says what they have in common, not which features are shortcuts in a given dataset.