---
type: paper
title: "Dropout Training as Adaptive Regularization"
authors: [Stefan Wager, Sida Wang, Percy Liang]
year: 2013
venue: "Advances in Neural Information Processing Systems 26 (NIPS 2013)"
arxiv: "1307.1493"
summary: "Reads dropout on generalized linear models as adaptive regularization: the noising penalty is label-independent, and for dropout noise its quadratic approximation is an L2 penalty scaled by the inverse square root of the Fisher diagonal."
review: draft
---

## What it shows

Let $X$ be the design matrix of the training inputs and $\delta$ the dropout probability, the probability with which a feature is set to zero.

> [!notation]
> - $\delta$ — the dropout probability: the probability with which a feature is set to zero at training time. The source writes it `\delta`; the wiki's conditions on dropout write the retention probability with the symbol declared in [[Dropout (definition)]].

- For generalized linear models, training with artificially noised features is equivalent to adding a penalty that does not depend on the labels (Eq. 5), so noising regularizes the model itself and can be compared with ridge or lasso; the common practice of predicting with clean features is formally justified for these models (Section 2).
- The quadratic approximation of the noising penalty (Eq. 6) is half the second derivative of the log-partition function times the variance of the noised prediction; it is verified against the exact penalty on a logistic regression with Gaussian perturbations and against the exact dropout penalty during training on a text-classification task (Figure 1).
- For dropout noise the quadratic penalty is an L2 penalty applied after normalizing the features by the inverse square root of the diagonal of an estimate of the Fisher information (Eq. 11); for linear regression it is ridge regression on the column-normalized design (Section 4).
- For logistic regression the penalty gives an advantage to confident predictions and small weights, and dropout should beat L2 regularization on features that are rare and positively co-adapted with others, because a weight is not penalized on the examples where its feature is zero (Section 4); a simulation with 50 rare features active 4% of the time and 1000 nuisance features shows dropout ahead of L2 on the instances where the rare features are active (0.73 against 0.66) and ahead on the full test set (0.55 against 0.53), the sampling error on each reported value being within $\pm 0.01$ (Table 3).
- A close relative of AdaGrad operates by repeatedly solving linearized dropout-regularized problems: replacing the L2 term of the linearized step by the dropout penalty gives an update first-order equivalent to adaptive stochastic gradient descent with the diagonal of the accumulated curvature as the scaling matrix, and as the iterate converges both estimates are consistent estimates of the Fisher information (Section 5, Eqs. 16--18).
- Because the penalty does not depend on the labels, unlabeled data can estimate it: a semi-supervised penalty with a discount factor tuned by cross-validation improves dropout training on six document classification data sets and reaches state-of-the-art accuracy on the IMDB reviews data set (Section 6, Tables 4 and 9).

## Limits

- The analysis is for generalized linear models, with the noising applied to the input features; the paper says it follows earlier work in studying feature dropout as a generic training method rather than the hidden-layer dropout of neural networks (footnote 1 of the introduction).
- The penalty identities are for the expected noised likelihood; the quadratic approximation is not convex and tends to overestimate the exact penalty near a prediction of one half and underestimate it for very confident predictions (Section 2.1).
- The claims about rare but co-adapted features are readings of the form of the penalty, confirmed by one designed simulation and by document classification experiments, not theorems about learned features; the paper's footnote is careful that dropout rewards rare features that are positively co-adapted with others, not all rare but discriminative ones.
- The connection with AdaGrad is first-order and approximate: the paper says the connection "is not perfect", since AdaGrad uses the inverse square root of the accumulated outer products where the dropout procedure uses the inverse (Section 5).