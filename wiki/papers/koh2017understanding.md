---
type: paper
title: "Understanding Black-box Predictions via Influence Functions"
authors: [Pang Wei Koh, Percy Liang]
year: 2017
venue: Proceedings of the 34th International Conference on Machine Learning (ICML), PMLR 70, 1885–1894
arxiv: "1703.04730"
summary: Uses influence functions, the derivative of the empirical risk minimizer under upweighting of one training example, to trace a prediction to training examples, with experiments on logistic regression and convolutional networks.
review: draft
---

## What it shows

- Defines the influence of upweighting a training example on the parameters of the empirical risk minimizer as the derivative of the minimizer with respect to the upweighting, and states it as minus the inverse Hessian of the empirical risk times the gradient of the loss on the example (Equation (1), Section 2.1; derived in Appendix A).
- Applies the chain rule to obtain the effect of upweighting an example on the loss at a test example, a closed form in the two gradients and the inverse Hessian (Equation (2)).
- Shows how to avoid forming the Hessian, by conjugate gradients or a stochastic Taylor expansion of the inverse Hessian applied to the test gradient, each Hessian-vector product costing about as much as a gradient (Section 3).
- Reports that the estimate tracks the change in test loss after removing an example and retraining, for logistic regression on 10-class MNIST with $n = 55{,}000$ and $p = 7{,}840$, and for a small convolutional network with 2,616 parameters in a non-converged, non-convex run with a damping term (Section 4, Figure 2).
- Reports that a smooth approximation of the hinge loss is needed for the estimate to track retraining of a linear SVM, with a Pearson correlation of 0.95 at smoothing $t = 0.001$ (Section 4.3, Figure 3).
- Uses the estimate on use cases: comparing the training points that two models rely on, constructing visually indistinguishable training-set attacks, finding the examples responsible for a domain mismatch, and prioritizing mislabeled examples for inspection (Section 5).

## Limits

The derivation is a first-order Taylor expansion around a minimizer, and the paper assumes the empirical risk is twice differentiable and strictly convex, with a positive-definite Hessian, and that the parameters minimize it; it says in Appendix A that the derivation is based on asymptotic arguments and is not fully rigorous. For non-convex or non-converged models the paper forms a damped quadratic approximation and reports that the estimate remains correlated with retraining in one such run. The paper asks how to handle more global changes, such as the influence of a subpopulation, as an open question (Section 7). [[basu2021influence]] reports that the estimate is much less accurate in deeper networks.