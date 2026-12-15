---
type: paper
title: "Null It Out: Guarding Protected Attributes by Iterative Nullspace Projection"
authors: [Shauli Ravfogel, Yanai Elazar, Hila Gonen, Michael Twiton, Yoav Goldberg]
year: 2020
venue: "ACL 2020"
arxiv: "2004.07667"
summary: "Introduces iterative nullspace projection, which removes a property from representations by repeatedly training a linear classifier for it and projecting out the classifier's row space."
review: draft
---

## What it shows

- Defines linear guarding of a set of representations for a discrete attribute, and proposes iterative nullspace projection (INLP): train a linear classifier predicting the attribute, project the representations onto its nullspace, and repeat on the projected representations until no classifier predicts the attribute better than the majority class (Sections 3 and 4).
- Proves, in the binary case and when each subsequent classifier is initialized at zero and trained with SGD under a convex loss, that any two protected-attribute classifiers found by the procedure are orthogonal, that the product of their nullspace projections is itself a projection onto the intersection of the nullspaces, and gives a bound on the damage to distances in the representation space (Appendix A.1).
- Reports that INLP reduces linear separability of binary gender in GloVe word embeddings and reduces the true-positive-rate gap of profession classifiers on the Biographies corpus on BOW, FastText and BERT representations, with moderate changes in main-task accuracy (Sections 6.1–6.3 and Tables 1–2).
- States as a limitation that the method removes only information available to linear classifiers: attributes are not protected against nonlinear classifiers, and the method is designed for a linear decoder (Section 7).

## Limits

The empirical evaluation is on English gender bias in word embeddings and biography classification. The guarantee is only linear guarding, and the paper notes that the training data must be sufficiently large and drawn from the same distribution as the test data for the fit to be representative (Section 7).
