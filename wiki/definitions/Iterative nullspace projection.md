---
type: definition
kind: procedure
summary: Removing a property from representations by training linear classifiers that predict it and projecting out the directions they use, until no linear classifier does better than majority.
axis: algorithm
source: "[[elazar2021amnesic]]"
locator: "Section 2.2"
review: draft
---

**Iterative nullspace projection** (INLP) removes a property from a set of representations with linear classifiers alone. It trains a linear classifier that predicts the property from the representations, reads the directions of the classifier's decision function as directions that carry the property, and projects the representations onto the nullspace of that classifier, so that the property can no longer be predicted from them linearly. It repeats this on the projected representations with a new classifier, until no classifier does better than majority.

```quote
Instead, we make use of a recently proposed algorithm called Iterative Nullspace Projection (INLP) Ravfogel et al. (2020). Given a labeled dataset of representations $H$, and a property to remove, $Z$, INLP neutralizes the ability to linearly predict $Z$ from $H$. It does so by training a sequence of linear classifiers (probes) $c_{1},...,c_{k}$ that predict $Z$, interpreting each one as conveying information on a unique direction in the latent space that corresponds to $Z$, and iteratively removing each of these directions. [...] By repeating this process until no classifier achieves above-majority accuracy, INLP removes all such features. [...] Therefore, we run INLP until the last linear classifier achieves a score within one point above majority accuracy on the development set.
```

## Remarks

The procedure removes a property only as far as linear classifiers find it: information about the property that no linear classifier can recover is left in the representation, and directions that correlate with the property are removed with it. The paper says this makes the removal an approximation of removing the property itself.

The classifiers are linear support-vector machines in the paper. The number of directions removed in one round is the number of classes of the property, since each class contributes a direction to the classifier.