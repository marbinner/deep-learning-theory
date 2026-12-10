---
type: foundation
summary: The distribution over inputs and labels, the hypothesis class, the loss, and the population and empirical risks, with the two facts the rest of the wiki uses.
home: "[[Foundations]]"
prerequisites: []
review: draft
---

> [!claim]
> A supervised learning problem is an unknown distribution over inputs and labels, a hypothesis class and a loss; the **risk** of a function is its expected loss on a new example, and the **empirical risk** is its average loss on the training sample. For a function fixed in advance and a bounded loss the two are close with high probability, while a guarantee for a function chosen by minimizing the empirical risk over a class needs convergence that holds uniformly over the class, which is exactly what makes the minimization consistent.

**Supervised learning** is the problem of returning a function that predicts the label of a new input from a sample of inputs with their labels. Most of the results in this wiki about risk, test error and generalization are stated in this setup or in a special case of it: a theorem about the test error of least squares, a bound on the generalization error of a network, or a learning curve all begin from a distribution, a class of functions and a loss. This page fixes those objects and states the two facts that the rest of the wiki uses: the empirical risk of a fixed function estimates its risk, and the step from one function to a function chosen from a class is a statement about uniform convergence. The definitions and the theorems follow the survey of von Luxburg and Schölkopf ([[vonluxburg2008statistical]]).

## Definition

The setup is built from three objects: a distribution generates the examples, a class says which functions are available, and a loss says what a mistake costs. The risk of a function then says how well it does.

![[Supervised learning problem]]

Nothing is assumed about the distribution. Von Luxburg and Schölkopf insist on this: the labels may be noisy or the classes may overlap, so the label need not be a function of the input, and the distribution is unknown to the learner, which is why the risk cannot be computed directly.

The functions the learner may return are fixed by a class.

![[Hypothesis class]]

The cost of a prediction is measured by a loss.

![[Loss function]]

A loss on one example becomes a statement about a whole function by averaging it over the distribution, which gives the risk.

![[Population risk]]

The risk is the quantity that a learner would minimize if it knew the distribution. It does not, and what it can compute is the average over the training sample.

![[Empirical risk]]

Their standard problem can now be stated in one sentence: given a sample drawn independently from an unknown distribution and a loss, construct a function whose risk is as close as possible to the risk of the Bayes classifier. The procedure that ignores the difficulty and simply minimizes the computable quantity is empirical risk minimization.

![[Empirical risk minimization]]

The rest of the theory asks when this procedure, or an algorithm that approximates it, returns a function whose risk is close to the best in the class. The answer has two halves, and they are the two facts below.

## Facts used in this wiki

The first fact is about a single function. If the loss is bounded, the average loss on the sample concentrates around its expectation, so the training error of a fixed function is a good estimate of its test error once the sample is large.

![[Empirical risk converges to the population risk at a fixed function]]

The bound is exponential in the number of examples and holds at every sample size, and it needs nothing of the class; it holds for any function fixed before the sample is drawn, but not for one chosen from the sample by an algorithm. The function returned by a learning algorithm is chosen from the sample, so the bound does not apply to it, and von Luxburg and Schölkopf show why this matters by an example. On the unit interval with uniformly drawn inputs and a threshold as the label, the function that agrees with the label on every training input and predicts one everywhere else has empirical risk zero and risk one half for the 0--1 loss. Its empirical risk is the smallest possible and says nothing about its risk.

The second fact replaces one function by a whole class. What is needed is that the empirical risk be close to the risk at every function of the class at once, and their theorem says that this property is exactly what makes empirical risk minimization work in the limit.

![[Consistency of a learning algorithm]]

![[Uniform convergence over a function class]]

![[Uniform convergence is necessary and sufficient for consistency of empirical risk minimization]]

The theorem is the reason a consistency statement is about a class rather than about a single predictor: it says which property of the class decides the question, and it does not say which classes have that property. They answer that in the binary case in Section 5.6. The VC dimension is finite exactly when empirical risk minimization is consistent.

![[Empirical risk minimization is consistent if and only if the VC dimension is finite]]

That characterization still says nothing about a finite sample size. Their Section 5 turns the property into bounds at a finite sample size, through the shattering coefficient, the VC dimension and the Rademacher complexity, which measure the capacity of the class. The wiki shows one of those bounds, [[Uniform convergence bound in terms of the shattering coefficient]], and it also has bounds of a different kind, such as [[Generalization error is bounded by the input-output mutual information]], which controls the gap at a finite sample size without passing through the shattering coefficient.

## Where it is used

- [[Bias-variance decomposition]] splits the risk of a predictor into a squared bias, a variance over training samples and the noise in the labels; it takes the distribution, the sample and the risk from this page.
- [[Double descent]] and the [[Random features model]] are about the risk of an estimator in this setup, computed exactly in a limit. The empirical risk is the quantity those estimators minimize, and the risk is the curve that is plotted.
- [[Overparameterization]], [[Benign overfitting]] and [[Interpolation]] concern what happens when the empirical risk reaches zero and the risk has to be explained by something other than the training error, which is the gap between the two facts above.
- [[Generalization error is bounded by the input-output mutual information]] and the [[PAC-Bayes bound controls the test error of a randomized classifier]] are bounds on the [[Generalization gap (definition)|generalization gap]] of an algorithm, at a finite sample size.
- [[VC dimension]] measures the size of a hypothesis class, the property that the last fact turns on; [[Concentration inequalities]] is the tool behind the first fact; and [[Pseudoinverse and least squares]] gives the closed form of a minimizer in the linear case, which several pages that use this setup take up.
- [[Uniform convergence]] is the concept of the second fact, and the page that asks how far it explains generalization in deep networks.
