---
type: concept
summary: "Bounding the gap between training and test error over a whole hypothesis class at once, and why this may be unable to explain deep learning."
home: "[[Generalization]]"
prerequisites: ["[[Linear predictor]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> Uniform convergence bounds the test error of every hypothesis in a class by its training error at once, but the networks that fit random labels have classes rich enough to break that bound, so it cannot explain their generalization.

**Uniform convergence** is the property that the empirical risk of a hypothesis class is close to its true risk over the whole class at once, so that a hypothesis that fits the training data well also fits new data well. It is the classical route from statistical learning theory to generalization: bound the [[generalization gap (definition)|generalization gap]] of every function in the class, and minimizing the training error becomes a guarantee on the test error. This page explains what uniform convergence is, why it matters, and why [[zhang2017understanding]] and [[dziugaite2017computing]] rule out VC-dimension, Rademacher complexity and uniform stability as possible explanations for generalization in deep networks: the same networks that generalize on real labels can fit random labels perfectly, and the model, its size, hyperparameters and the optimizer are the same in the true-label and random-label runs.

## Intuition

In the [[Linear predictor|supervised learning]] setting, the goal is to find a hypothesis $f$ in a class $\mathcal{F}$ whose risk $R(f) = \mathbb{E}\, \ell(f(x), y)$ on new data drawn from $\mathcal{D}$ is small. Training sees only the empirical risk $\hat R(f) = \frac{1}{n} \sum_{i=1}^{n} \ell(f(x_i), y_i)$ on a sample $S$, and returns a hypothesis that minimizes it. The question is whether a small empirical risk implies a small true risk. For one fixed hypothesis the two agree as $n \to \infty$ by the law of large numbers, but the hypothesis is chosen after the data is seen, so the convergence must hold over the whole class at once. Uniform convergence says

$$\sup_{f \in \mathcal{F}} \left| R(f) - \hat R(f) \right| \le \varepsilon(n, \mathcal{F}, \delta)$$

with probability at least $1 - \delta$, where $\varepsilon$ shrinks as the sample grows. If such a bound holds, any hypothesis with a small empirical risk has a small true risk: the gap is controlled for every function in the class, not just the one the algorithm happened to return.

The classical capacity measures bound this quantity. The [[Rademacher complexity]] of a class measures its ability to fit random signs, and the [[VC dimension]] of a binary class and the fat-shattering dimension of a real-valued class measure how many points it can fit arbitrarily. A class with a small capacity measure cannot fit arbitrary labelings of a finite sample, and that limitation is what keeps the gap small. [[zhang2017understanding]] show that the networks that fit random labels do so with zero training error while their test error is no better than random chance, because there is no correlation between the training labels and the test labels; the paper's point is about the networks SGD trains to zero training error on the random labels it was given, not about the vacuity of a bound for an arbitrary class.

## The smallest model that shows it

The simplest class that shows both uniform convergence and its failure is the class of [[Linear predictor|linear predictors]] $f(x) = x^\top w$ with $w \in \mathbb{R}^d$. [[zhang2017understanding]] consider the empirical risk minimization problem $\min_w \frac{1}{n}\sum_{i=1}^n \ell(w^\top x_i, y_i)$ over $n$ distinct points $x_i$ in $\mathbb{R}^d$ and note that "if $d \ge n$, then we can fit any labeling": when the $n \times d$ design matrix $X$ has rank $n$, the system $X w = y$ has infinitely many solutions for every label vector $y$, so the class interpolates any labeling, including a random one ([[zhang2017understanding]], Section 5).

This linear case is where the [[Generalization puzzle]] first appears. A linear model with $d \ge n$ can memorize a random labeling, yet the [[Minimum-norm least squares estimator]] that training reaches still generalizes on real labels. [[zhang2017understanding]] note that the source of generalization is not necessarily easy to understand even for linear models, and ask which of the infinitely many global minima of the empirical risk generalize and which do not (Section 5).

## Formal statement

Uniform convergence is a property of a class and a distribution, not a single theorem. The classical bounds say that if the class has a small capacity measure then the gap is small with high probability, and the first such bound for the networks this page is about is the Rademacher bound. [[zhang2017understanding]] define the empirical Rademacher complexity of a class $\mathcal{H}$ on a sample as the ability of the class to fit random signs,

$$\hat R_n(\mathcal{H}) = \mathbb{E}_\sigma \left[ \sup_{h \in \mathcal{H}} \frac{1}{n} \sum_{i=1}^{n} \sigma_i h(x_i) \right] ,$$

where the signs $\sigma_i \in \{-1, +1\}$ are independent uniform, and note that this definition "closely resembles our randomization test": since the networks fit random labels perfectly, the paper expects the complexity to be near its trivial upper bound, $\hat R_n(\mathcal{H}) \approx 1$, which "does not lead to useful generalization bounds in realistic settings" ([[zhang2017understanding]], Section 2.2). The same reasoning applies to the VC dimension and the fat-shattering dimension, "unless we further restrict the network", and the norm-based bounds that do apply to restricted networks "do not seem to explain the generalization behavior that we observe" ([[zhang2017understanding]], Section 2.2).

[[zhang2017understanding]] prove that a two-layer ReLU network can represent any labeling of a finite sample:

![[Two-layer ReLU networks can represent any labelling of a finite sample]]

The construction in [[zhang2017understanding]] Theorem 1 has one hidden unit per training point. It says that a setting of the weights exists for every labeling; the paper does not say that stochastic gradient descent finds it. The empirical statement that training does find such fits is [[Deep networks fit random labels]].

A bound that is non-vacuous on these networks is data-dependent: [[dziugaite2017computing]] compute PAC-Bayes bounds whose distribution over hypotheses is optimized on the sample, the first explicit non-vacuous numerical generalization bounds for deep networks in the modern deep-learning regime:

![[PAC-Bayes bound controls the test error of a randomized classifier]]

The bound holds for a *stochastic* neural network whose weights are drawn from the learned distribution $Q$, and [[dziugaite2017computing]] compute data-dependent bounds by optimizing over $Q$ obtained from the SGD solution. The data dependence is essential, the paper reports: the VC dimension of neural networks is "typically bounded below by the number of parameters", so "one needs as many training data as parameters before (uniform) PAC bounds are nonvacuous", and on MNIST even $72$ hidden units in the first layer yield vacuous bounds. They also find that the Rademacher bounds for ReLU networks they evaluate, which use the $\ell_1$ path norm of Neyshabur et al. (2015), are vacuous on the SGD solutions they train on a binary variant of MNIST, even with an optimistic choice of the constant $L$.

## Evidence and limits

The randomization test of [[zhang2017understanding]] changes the labels and holds the architecture, the number of parameters, the optimizer and the hyperparameters fixed, and the test error jumps to chance while the training error stays near zero. The bound computations of [[dziugaite2017computing]] show what survives when the bound is allowed to depend on the data.

The limit of this argument is what the papers themselves say it is. [[zhang2017understanding]] report that the findings "rule out all of VC-dimension, Rademacher complexity, and uniform stability as possible explanations" for these networks, and the authors of [[dziugaite2017computing]] note that their result "does not necessarily rule out the existence of nonvacuous bounds under the same or similar hypotheses". The norm-based bounds restrict the class to networks with bounded norms, although [[zhang2017understanding]] report that even the generalizations to other norms "do not seem to explain the generalization behavior that we observe". The PAC-Bayes bounds [[dziugaite2017computing]] compute are in the range $16$–$22\%$ on a binary variant of MNIST, against Chernoff bounds on the held-out data of about $3\%$, and they bound a stochastic neural network rather than the deterministic solution.

[[arpit2017closer]] look at the learning algorithm rather than the class: its effective capacity is the set of hypotheses it can reach on some dataset. They report that on the datasets where $20\%$ to $80\%$ of the training data is replaced with label noise, the network reaches its maximum validation accuracy before it reaches high training accuracy, and that gradient-based optimization behaves differently on real data than on noise. These are observations, not a theory: they support the fact that DNNs do not use brute-force memorization to fit real datasets, without saying what the networks learn instead.

## Relation to other ideas

The [[Generalization puzzle]] is the question this hub is about, and its neighbours are the other classical explanations and the alternatives the puzzle points to:

- [[Memorization of random labels]] is the phenomenon the randomization test exhibits: the network fits random labels perfectly yet generalizes on real labels.
- [[Rademacher complexity]] is the capacity measure that bounds the uniform convergence gap, and [[zhang2017understanding]] expect it to be near its trivial upper bound for the classes of the networks they test.
- [[PAC-Bayes bounds]] are the data-dependent bounds that replace the uniform convergence bound; see [[PAC-Bayes bound controls the test error of a randomized classifier]] and [[dziugaite2017computing]].
- [[Algorithmic stability]] is a property of the training algorithm rather than the class and is independent of the labeling of the training data, so it is not strong enough to distinguish the models trained on the true labels from those trained on random labels ([[zhang2017understanding]]).
- [[Implicit bias of gradient descent]] is the direction the puzzle points to: if the class cannot separate the runs, the algorithm's choice among the interpolating solutions can.
- [[Effective capacity of a learning algorithm (definition)]] is the notion [[arpit2017closer]] formalize: the set of hypotheses the algorithm can reach on some dataset, which for these networks contains the random-label fits and depends on the data.

What is open is the question the hub asks: a property of the model, the algorithm or the data that predicts, for networks of the same capacity, which ones generalize. [[zhang2017understanding]] and [[dziugaite2017computing]] leave this open; the experiments above are the shape of the search for an answer.

> [!notation]
> - $\varepsilon$ — the size of the uniform convergence bound: how far the worst-case gap over the class can be.
> - $\delta$ — the confidence: the bound holds with probability at least $1 - \delta$.
> - $h$ — a hypothesis: a function from inputs to predictions.
