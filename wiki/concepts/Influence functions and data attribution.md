---
type: concept
aliases: [Data attribution, Influence function, Influence functions]
summary: Estimating how a model's prediction would change if one training example were upweighted or removed, by differentiating the trained parameters with respect to that example.
home: "[[Generalization]]"
prerequisites: ["[[Empirical risk minimization]]", "[[Logistic loss]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> An influence function estimates how a model's prediction would change if one training example were upweighted, removed or altered, by differentiating the trained parameters with respect to the weight of that example ([[koh2017understanding]]).

**Influence functions and data attribution** are the methods that answer a question about a trained model backwards: not what the model predicts, but which training examples made it predict that. The [[hammoudeh2024training|survey of Hammoudeh and Lowd]] calls the object of these methods the pointwise training data influence of one training example on one test prediction, and groups the methods that estimate it into retraining-based methods, which train the model again on subsets of the data, and gradient-based estimators, which use the gradients of the training and test losses ([[hammoudeh2024training]]). Influence functions are the classic gradient-based estimator, and the technique comes from robust statistics ([[koh2017understanding]]). They replace the retraining of leave-one-out influence by a derivative of the trained parameters, so that the cost of explaining one prediction falls from $n$ trainings to one inverse-Hessian vector product and $n$ inner products ([[koh2017understanding]]). The derivative is available in closed form when the training objective is twice differentiable and strongly convex, and the estimate is then an approximation whose accuracy depends on how far the trained model is from that setting; in deep networks that setting often does not hold ([[basu2021influence]]).

## Intuition

Training data reach a prediction only through the parameters, and for a model trained by gradient descent the training examples act through the training gradients ([[hammoudeh2024training]]). To ask what one example did, give it more or less weight. Replace the training objective $\mathcal{L}$ by $\mathcal{L} + \varepsilon\, \ell(f(x;\theta), y)$ for the example $(x,y)$: at $\varepsilon = 0$ nothing changes, at $\varepsilon > 0$ the example counts more, and at $\varepsilon = -1/n$ it is gone from the average. The derivative of the minimizer with respect to $\varepsilon$ at zero is the [[influence of a training example on the parameters]], the direction in which the trained parameters move when the example starts to count.

Two gradients set that direction. The gradient of the loss on the example says where the parameters would have to move to fit it, and the inverse Hessian of the objective rescales that direction by how much the rest of the sample resists the move. For logistic regression, Koh and Liang draw both consequences: a training example with a high training loss tends to have a high influence, so outliers can dominate the parameters, and a direction in which the other examples vary little is cheap to move in, so an example whose gradient points that way has a high influence ([[koh2017understanding]]). Their Figure 1 sets the estimate beside variants of it that drop the training-loss term, the Hessian, or both, for a test image of the binary task below ([[koh2017understanding]]).

## The smallest model that shows it

The smallest case is a linear model with a convex loss and a ridge penalty, so that the objective is strongly convex and the closed form applies. Koh and Liang use logistic regression, whose gradient on an example is its input scaled by the derivative of its loss at the example's margin, and whose Hessian is a weighted covariance of the inputs ([[koh2017understanding]]). The influence of a training example on the loss at a test example is then minus the inner product of the test gradient with the inverse Hessian applied to the training gradient.

In their binary task of telling the digit 1 from the digit 7 on MNIST, the paper compares the estimate with variants of it for an arbitrary test image: without the training-loss term, without the Hessian, and without both, the last of which is a scaled inner product of the two images ([[koh2017understanding]]). The paper then uses the same estimator on a convolutional network, where the objective is neither convex nor at a minimizer, and forms a damped quadratic approximation of the loss around the trained parameters ([[koh2017understanding]]).

## Formal statement

The quantity that all the methods on this page estimate is pointwise influence: one training example, one test example, one number.

![[Pointwise training data influence]]

The influence function is the derivative of the trained parameters with respect to the weight of an example.

![[Influence of a training example on the parameters]]

For a strongly convex, twice differentiable objective the derivative has a closed form.

![[Upweighting a training example moves the minimizer by its influence function]]

Removing an example is the case $\varepsilon = -1/n$, and the linear term of the change is the estimate that is computed in practice.

![[The change in parameters from removing an example is linear in its influence]]

The estimator needs one inverse-Hessian vector product per test example, and then one inner product per training example.

![[Influence function estimate of leave-one-out influence]]

The sign is the source's: a positive value means that the training example lowers the test loss. The derivative of the test loss with respect to upweighting the example is minus $n$ times that value ([[hammoudeh2024training]]; [[koh2017understanding]]).

## Evidence and limits

The closed form is a derivative at zero upweighting; the quantity that the estimator reports is the linear extrapolation of that derivative to $\varepsilon = -1/n$, and in a deep network it uses a Hessian that need not be positive definite ([[koh2017understanding]]; [[hammoudeh2024training]]). Basu, Pope and Feizi compare the estimate with actual retraining over a range of architectures and datasets, and report that the comparison degrades as the network gets deeper ([[basu2021influence]]).

![[Influence estimates are fairly accurate in shallow networks and often erroneous in deep ones]]

The same study reports that the penalty and the choice of test example change the accuracy on a single small network ([[basu2021influence]]).

![[The accuracy of an influence estimate depends on the ridge penalty and the test example]]

A group raises two questions. Can the estimate rank groups by how much a prediction changes, and can it predict the size of that change? [[koh2019accuracy]] compare the two by retraining.

![[Effect of removing a group of training examples]]

![[Group influence ranks subsets well even when it misestimates the size of their effects]]

Three limits follow from what the papers state. First, the derivation assumes the parameters minimize the objective; a network stopped after a fixed number of steps does not, and the Hessian at the stopped parameters may have negative eigenvalues, which the paper addresses with a damping term and a quadratic approximation ([[koh2017understanding]]; [[basu2021influence]]). The survey states the same assumptions as stationarity, convexity and a positive-definite Hessian, and notes that they often fail for deep models ([[hammoudeh2024training]]). Second, the inverse-Hessian vector product is itself estimated for large models, and the stochastic estimate is less accurate than the exact one, more so as the network gets deeper ([[basu2021influence]]; [[hammoudeh2024training]]). Third, a coherent group of training examples can have a larger influence than the sum of its pointwise influences, so adding up the estimates understates a group's effect ([[hammoudeh2024training]]). The first limit is structural: the closed form is about the derivative at zero upweighting, and the estimator evaluates the linear term of that change at $\varepsilon = -1/n$ ([[koh2017understanding]]).

## Relation to other ideas

Influence functions are one way to attribute a prediction; the alternatives differ in what they hold fixed and what they compute.

- **Leave-one-out retraining.** The definition of pointwise influence is a counterfactual: retrain the model without the example and compare. This costs $n$ retrainings, which is the quantity the influence function replaces by a derivative, and it is the ground truth against which the estimate is measured in the experiments above ([[hammoudeh2024training]]; [[basu2021influence]]).
- **Shapley values.** A Shapley value of a training example averages its marginal effect over all subsets of the training sample, with every subset size weighted equally, rather than taking the leave-one-out case alone; computing it exactly needs up to $2^n$ models, and the survey describes the sampling estimators used instead ([[hammoudeh2024training]]).
- **TracIn.** Rather than differentiating at the final parameters, TracIn follows the loss on the test example through the training iterations and sums, over the iterations in which the example was in the batch, a first-order estimate of how much that step changed the test loss ([[hammoudeh2024training]]).
- **Representer point methods.** For a model with an L2-regularized objective, the representer theorem writes the prediction as a sum of per-example terms, which gives an attribution without a Taylor expansion ([[hammoudeh2024training]]).
- **Uses.** The estimator has been used to compare what two models rely on, to find examples responsible for a domain mismatch, to prioritize mislabeled examples for inspection, and to construct visually indistinguishable training-set attacks ([[koh2017understanding]]).

When do group rankings survive a change of model? The high correlations that [[koh2019accuracy]] measured for regularized linear classifiers give one point of comparison. Basu, Pope and Feizi conclude that the fragility of the estimates in deep networks calls for more robust estimators, and report preliminary group-influence correlations of 0.01 to 0.21 in their deep networks ([[basu2021influence]]). The survey lists group influence rather than pointwise influence, guarantees on the accuracy of an estimate, and scalability among the directions for future work ([[hammoudeh2024training]]).