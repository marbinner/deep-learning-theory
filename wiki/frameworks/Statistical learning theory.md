---
type: framework
summary: "The framework of hypothesis classes, capacity measures and uniform convergence."
home: "[[Frameworks]]"
prerequisites: ["[[Supervised learning setup]]"]
review: draft
---

> [!claim]
> Statistical learning theory turns "the classifier fits the sample but not the world" into a question about one number: the capacity of the class of functions the algorithm chooses from. A class with a finite [[VC dimension (definition)|VC dimension]] makes [[Empirical risk minimization]] consistent, and its [[Shattering coefficient of a function class|shattering coefficient]] gives a bound on the risk of every function in it that holds for every distribution; for the class of all functions the bound does not vanish and empirical risk minimization is inconsistent.

**Statistical learning theory** is the branch of learning theory that asks what makes learning from examples possible, and answers it with worst-case bounds: given a [[Hypothesis class|hypothesis class]] $\mathcal{F}$ and a [[Supervised learning problem|supervised learning problem]] whose examples are drawn independently from an unknown distribution, it bounds the [[Population risk|risk]] of the function an algorithm returns in terms of its [[Empirical risk|empirical risk]] and a measure of the capacity of $\mathcal{F}}$ ([[vonluxburg2008statistical]], Section 2). The support vector machine builds on its large-margin bound ([[vonluxburg2008statistical]], Section 5.8). Its statements are of one kind: bounds and consistency results that hold for every distribution and every function in the class at once, and that make no prior assumption on the distribution ([[vonluxburg2008statistical]], Section 6).

## The idea

The framework rests on one asymmetry. The quantity that decides whether a classifier is good, its [[Population risk|risk]] $R(f)$, is the expected [[Loss function|loss]] over the unknown distribution and cannot be computed; the quantity the learner has, the [[Empirical risk|empirical risk]] $\hat R(f)$, is the average loss on the $n$ training examples ([[vonluxburg2008statistical]], Section 2.2). For one fixed function the law of large numbers closes the gap: $\hat R(f)$ converges to $R(f)$ as $n$ grows, and the Chernoff bound says how fast ([[vonluxburg2008statistical]], Section 4.1). But the function is not fixed: it is chosen after the sample is seen, so the convergence has to hold over the whole class at once. That property is [[Uniform convergence over a function class|uniform convergence]], and it is exactly what decides whether empirical risk minimization works in the limit ([[vonluxburg2008statistical]], Section 4.3):

![[Uniform convergence is necessary and sufficient for consistency of empirical risk minimization]]

The necessity half is the sharp part of the theory: a class over which the empirical risks do not converge uniformly is a class over which empirical risk minimization fails, and the survey's counterexample is the class of all functions, in which a minimizer fits the sample perfectly and still has risk one half against a best risk of zero ([[vonluxburg2008statistical]], Section 4.2).

Uniform convergence is a property, not a number, and the second move of the theory is to replace it by numbers that can be computed: capacity measures of the class. The first is combinatorial. The [[Shattering coefficient of a function class|shattering coefficient]] $\Pi_{\mathcal{F}}(n)$ counts the labelings of $n$ inputs that the class can realize, and the [[VC dimension (definition)|VC dimension]] is the largest $n$ it realizes all $2^n$ of. A finite VC dimension forces the shattering coefficient to grow only polynomially ([[Sauer-Shelah lemma]]), and that growth is what makes the bound below vanish:

![[Uniform convergence bound in terms of the shattering coefficient]]

The two facts together give the characterization of the theory, in which the finiteness of one combinatorial number is exactly the condition for an algorithm to work in the limit:

![[Empirical risk minimization is consistent if and only if the VC dimension is finite]]

The chain is the whole framework in one line: a finite VC dimension gives polynomial growth of the shattering coefficient, that growth makes the bound of the last statement vanish as $n$ grows, and the vanishing bound gives consistency. The [[VC dimension]] page works the same chain out on the affine hyperplanes and on thresholded sine waves, the first with a finite dimension equal to its number of parameters, the second with infinite dimension and one parameter: capacity is not the count of parameters.

Two further capacity measures appear on the page. The [[Rademacher complexity]] of a class measures its ability to fit random signs; unlike the shattering coefficient it depends on the distribution, and the bounds built on it are usually sharper ([[vonluxburg2008statistical]], Section 5.7). The margin of a linear classifier bounds the VC dimension of the class of separators with that margin, which is what the support vector machine is built on ([[vonluxburg2008statistical]], Section 5.8). All of them enter bounds of one shape,

$$R(f) \le \hat R(f) + \mathrm{capacity}(\mathcal{F}) + \mathrm{confidence}(\delta),$$

with a term that measures the capacity of the class and a term that measures how confident the statement is, which hold for every function in the class and every distribution, and are therefore worst-case statements: the survey notes that they are governed by the "worst" or "most badly behaved" function in the class, and that natural classifiers do not tend to pick it ([[vonluxburg2008statistical]], Section 5.9).

> [!notation]
> - $\mathrm{capacity}$ — a measure of the capacity of a function class: the shattering coefficient, the VC dimension, or the Rademacher complexity, each turned into a term of the bound.
> - $\mathrm{confidence}$ — the confidence term of the bound: how large the sample is and how much failure probability the statement allows.

Finally, the framework separates the two errors that a small class and a large class make in opposite directions. The excess risk over the best possible function splits into an estimation error, $R(f_n) - \inf_{f \in \mathcal{F}_n} R(f)$, which shrinks as the sample grows but grows with the capacity of the class, and an approximation error, $\inf_{f \in \mathcal{F}_n} R(f) - \text{Bayes risk}$, which shrinks as the class grows and is a property of the target. This is the [[Bias-variance decomposition|bias-variance]] trade-off in the language of risk, and the class is the means of balancing the two.

## A worked example

The smallest setting in which the framework's logic runs end to end is binary classification with the [[Zero-one loss|0--1 loss]], in which the risk of a classifier is the probability that it predicts the wrong label. Take the input space to be the interval $[0,1]$ with the uniform distribution, and let the label be $+1$ with probability $0.9$ and $-1$ with probability $0.1$ at every input, independently. The [[Bayes risk]] is $0.1$, attained by the classifier that predicts $+1$ everywhere.

The one-nearest-neighbour classifier is not consistent here. A training point carries the label $-1$ with probability $0.1$, and the prediction of the nearest neighbour copies that point's label, so the risk is the probability that the true label and the neighbour's label disagree, $\approx 0.9 \cdot 0.1 + 0.1 \cdot 0.9 = 2 \cdot 0.1 \cdot 0.9 = 0.18$, and stays near it as the sample grows: the classifier trusts one label, noise included, and the noise does not wash out as $n$ grows ([[vonluxburg2008statistical]], Section 3), the paper's own derivation being approximate (its $\approx$ suppresses the sampling variation). The $k$-nearest-neighbour classifier with $k$ growing but $k/n$ tending to zero converges in risk to the Bayes risk for every distribution — Stone's theorem, which the survey states:

Let the examples of a supervised learning problem be drawn independently from any distribution, and let $f_n$ be the $k$-nearest-neighbour classifier built on $n$ of them, with $k \to \infty$ and $k/n \to 0$. Then the risk of $f_n$ converges to the Bayes risk for every distribution: the rule is universally Bayes-consistent ([[vonluxburg2008statistical]], Theorem 2).

The theorem is about the growth of the neighbourhood, not of the class: for fixed $k$ the class of $k$-nearest-neighbour classifiers is a class of piecewise constant functions whose pieces grow with $k$, so the class becomes smaller as $k$ grows ([[vonluxburg2008statistical]], Section 3), and consistency needs $k$ to grow with $n$ while $k/n$ tends to zero. The same sample shows the other failure. Let the class be all functions from $[0,1]$ to $\{-1,+1\}$ and let the labels be deterministic, $-1$ below $0.5$ and $+1$ above. The function that copies the training labels and predicts $+1$ elsewhere fits the sample perfectly, has empirical risk zero, and has risk $0.5$ on new examples: it has memorized, and empirical risk minimization over the class of all functions is inconsistent ([[vonluxburg2008statistical]], Section 4.2). The survey's lesson is about the class: unless the class is restricted, empirical risk minimization cannot work ([[vonluxburg2008statistical]], Section 4.2).

## What it has explained

- **When empirical risk minimization works at all.** The characterization above: consistency of empirical risk minimization over a class is equivalent to uniform convergence over it, and to a finite VC dimension for binary classes ([[vonluxburg2008statistical]], Theorems 3 and 6). The [[VC dimension]] page states both directions with their sources.
- **How fast the risk approaches the best risk in the class.** The bound on the shattering coefficient turns the characterization into a finite-sample statement of the shape above, and the [[Approximation theory|approximation]] side is handled by letting the class grow with the sample:

![[A nested sequence of empirical risk minimizers is Bayes-consistent]]

  The first condition says the capacity may grow, but slowly; the second says the larger classes must eventually contain, or approximate, the best function. The theorem is where the worst-case bounds meet the distribution: the estimation error is controlled for every distribution at once, but the approximation error has to be checked against the target.

- **Why no classifier is good for every problem.** Averaged over all distributions, every classifier performs the same, and for every classifier and every sample size there is a distribution on which it is no better than random guessing:

![[No classifier is better than random guessing on average over all distributions]]

  Learning therefore requires assumptions on the distribution, just as consistency requires assumptions on the class; the survey's conclusion is that the two restrictions go together ([[vonluxburg2008statistical]], Section 8).

## Where it stops working

The framework's bounds are worst-case over the class and over the distribution, and the survey says what that costs: the capacity concepts "do not take into account particular properties of the distribution at hand", so they "often lead to rather loose bounds" ([[vonluxburg2008statistical]], Section 5.6). Three limits are the ones that matter for the rest of this wiki.

**The bound is vacuous where deep learning lives.** The classes of the networks this wiki studies can fit any labeling of a finite sample — [[zhang2017understanding]] exhibit a two-layer ReLU network with $2n+d$ weights that represents any function on a sample of $n$ points, and expect the empirical [[Rademacher complexity]] of the corresponding classes to be at its trivial bound — so the inequality above guarantees nothing for them ([[Uniform convergence]]). Networks trained to zero training error on real labels generalize anyway ([[dziugaite2017computing]], citing [[zhang2017understanding]]); [[zhang2017understanding]] rule out VC dimension, Rademacher complexity and uniform stability as explanations of the generalization of state-of-the-art networks, on the strength of the random-label experiments, and the data-dependent [[PAC-Bayes bounds]] of [[dziugaite2017computing]] are, to its authors' knowledge, the first explicit non-vacuous numerical bounds computed for trained networks in this regime.

**The bounds say nothing about the algorithm.** A bound of the shape above holds for every function in the class, so it covers the output of empirical risk minimization, of a regularized method, or of any other rule that returns a function of the class, and it is silent on which of them training actually reaches ([[vonluxburg2008statistical]], Section 5.5). The implicit bias of the optimizer is outside the framework.

**The consistency results are limits.** They say what happens as $n \to \infty$, and the no-free-lunch statement above says what happens at every finite sample size; between the two, the rates of the estimation error depend on the capacity and the rates of the approximation error can be arbitrarily slow without assumptions on the target ([[vonluxburg2008statistical]], Section 7.4). For the networks of practice the [[VC dimension (definition)|VC dimension]] of the class is typically bounded below by the number of parameters, so uniform [[PAC-Bayes bounds|PAC bounds]] are vacuous until the sample is as large as the parameter count ([[dziugaite2017computing]]).

The framework's neighbours in the hub cover what it leaves: [[PAC-Bayes bounds]] for data-dependent bounds, [[Minimum description length]] and [[Bayesian deep learning]] for the prior-driven views, and [[Statistical mechanics of learning]] for typical-case formulas in solvable models.
