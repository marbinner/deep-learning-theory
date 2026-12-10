---
type: definition
kind: property
aliases: [Reliability of a probabilistic classifier]
summary: A probabilistic classifier is calibrated when the distribution of the label given the prediction is the prediction itself.
source: "[[vaicenavicius2019evaluating]]"
locator: "Section 2, Eq. (1)"
review: draft
---

Let there be $C$ classes, so that the label space is $\mathcal{Y} = \{1, \dots, C\}$, and let $g \colon \mathcal{X} \to \Delta_{C-1}$ be a probabilistic classifier, where $\Delta_{C-1}$ is the probability simplex over the $C$ classes. The classifier is **calibrated**, or reliable, when for every predicted distribution $\mu$ at which the conditional is defined and every class $k$,

$$\mathbb{P}(Y = k \mid g(X) = \mu) = \mu_k ,$$

the probability being over the joint distribution of the input and the label. Equivalently, the conditional distribution of the label given the prediction is the prediction: $\mathbb{P}(Y \in \cdot \mid g(X) = \mu) = \mu$.

```quote
In safety-critical applications, it is pivotal for a model to possess an adequate sense of uncertainty, which for probabilistic classifiers translates into outputting probability distributions that are consistent with the empirical frequencies observed from realized outcomes. A classifier with such a property is called calibrated.
```

> [!notation]
> - $g$ — the probabilistic classifier: a map from inputs to distributions over the classes.
> - $C$ — the number of classes.
> - $\Delta_{C-1}$ — the probability simplex over $C$ classes.
> - $\mu$ — a predicted distribution over the classes, an element of the simplex.
> - $Y$ — the label of an input, a random variable with values in $\mathcal{Y}$.

## Remarks

- This is calibration of the whole distribution that the classifier reports. The weaker condition that only the probability of the predicted class matches its frequency is [[Confidence calibration]]; the two are equivalent for two classes and differ in general, as [[Confidence calibration does not imply calibration]] shows.
- The source calls such a classifier reliable or calibrated, and writes the condition as `P[Y ∈ · | g(X)] = g(X)`.
- The source's Examples 2 and 3 read calibration through a function of the prediction and of the label, such as the identity of the predicted class; every such *calibration lens* gives a condition that a calibrated classifier satisfies, and the condition with the predicted class alone is [[Confidence calibration]].
