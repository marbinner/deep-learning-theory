---
type: concept
summary: "Fitting data smoothly requires many more parameters than fitting it at all."
home: "[[Generalization]]"
prerequisites: ["[[Overparameterization]]", "[[Interpolation]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> A model that fits its training data below the noise level with a bounded Lipschitz constant needs on the order of the number of samples times the input dimension in parameters, for any smoothly parametrized class and any distribution of the inputs that concentrates as high dimension does.

The **law of robustness** is a lower bound on the number of parameters of a model that fits its data smoothly. [[bubeck2023universal]] prove it for any function class that is smoothly parametrized by $p$ parameters, each of size at most a polynomial in $n$ and $d$, and for any distribution of the inputs that satisfies isoperimetry, or is a mixture of such distributions with $10^4 k\log(8k/\delta) \le n\varepsilon^2$; isoperimetry is the concentration of Lipschitz functions that the Gaussian, the sphere and many other high-dimensional distributions share. The bound is that the Lipschitz constant of a model which fits the sample below the noise level is at least of order the square root of $nd/p$, up to logarithmic factors, so a model that has to be robust, in the sense of a small Lipschitz constant, needs on the order of $nd$ parameters. The classical count, one parameter per equation to be satisfied, is off by the input dimension. The source presents this as a partial explanation of why deep networks are so much larger than the classical count suggests, and it calls the comparison with the robust accuracy of trained networks highly speculative.

## Intuition

The mechanism is concentration. Under isoperimetry every Lipschitz function is nearly constant on almost all of its domain: the probability that it differs from its median by a given amount is exponentially small in the dimension and in the square of that amount, measured against the square of its Lipschitz constant. A function that fits a sample whose labels take two values has to be near $+1$ on the points labelled $+1$ and near $-1$ on the others, and one of those two level sets is far from the median, so it has probability at most exponentially small in that ratio. Every point of the sample has to fall in the level set that matches its label, so the probability that one fixed smooth function fits them all is exponentially small in the number of points times the ratio above, so long as both labels appear a constant fraction of the time. A union bound over the class, whose size grows exponentially in the number of parameters, then turns this into a lower bound on the parameters. This is the shape of the argument in Section 2 of [[bubeck2023universal]], and the paper's Theorem 2 carries it out for a finite class.

The other half of the argument is where the noise enters. Fitting below the noise level means fitting part of the labels that the target function cannot explain, so the model has to correlate with the noise. [[bubeck2023universal]] make this precise in their Lemma 2.1: a function that fits better than the noise level must have a positive inner product with the noise part of the labels on the sample, and it is that correlation which the concentration argument rules out for a smooth function. This is why the law needs the noise to be present: without it a smooth function in the class could fit the sample exactly and no bound would follow.

## The smallest model that shows it

The law was first conjectured for two-layer networks with Gaussian inputs, as [[bubeck2023universal]] notes; what the paper proves is the general statement, for any smoothly parametrized class with parameters of polynomial size. The setting in which the bound can be seen exactly is the endpoint of the tradeoff. A sum of radial basis functions, one bump around each training point, fits any labels in $[-1,1]$; when the points of the sample are far enough apart the values on the sample extend to a function whose Lipschitz constant is of order one. The construction is determined by the sample itself, so it costs $n(d+1)$ parameters, which is the bound of the law at a Lipschitz constant of order one.

![[A radial basis interpolant attains the parameter bound]]

The same construction gives the whole curve. [[bubeck2023universal]] projects the inputs onto a subspace of dimension $p/n$, whose points are separated by a smaller distance, and puts the same bumps on the projected points: they cost $p$ parameters and have a Lipschitz constant of order the square root of $nd/p$, which is the bound of the law. The two ends of the curve are therefore both reached: $n$ parameters fit the data, and a smooth interpolation needs on the order of $nd$.

## Formal statement

The law is the following theorem, in the form that [[bubeck2023universal]] proves it. Its conditions are the isoperimetry of the inputs, or a mixture of such distributions whose number of components is small against the sample size, labels in $[-1,1]$, a positive noise level, a smooth parametrization by $p$ bounded parameters, a fit below the noise level, and a dimension large compared with the Lipschitz bound.

![[Parameter lower bound for a smooth fit]]

Read the bound as a tradeoff rather than as a statement about one model, which is how [[bubeck2023universal]] puts it: for a fixed number of samples and a fixed dimension, the smallest Lipschitz constant that a fit below the noise level can have grows as the number of parameters falls, and for a fixed Lipschitz constant the number of parameters needed grows in proportion to $nd$.

For networks the bound becomes the following, with the depth in place of one factor of the parameter count, as [[bubeck2023universal]] derives it in Section 3.

![[A deep network that fits smoothly needs on the order of n d parameters]]

## Evidence and limits

The bound is attained at the endpoint, so its dependence on the number of parameters cannot be improved by more than a constant. At $p = nd$ a Lipschitz constant of order one suffices, and [[parameter lower bound for a smooth fit]] says that a smaller number of parameters forces a larger Lipschitz constant; [[bubeck2023universal]] states the pair as its Theorem 1 being essentially best possible at a constant Lipschitz constant.

The evidence that the law describes trained networks is indirect, and [[bubeck2023universal]] says so. It compares with the robust accuracy of adversarially trained networks on MNIST, where the accuracy rises sharply at around $2 \times 10^5$ parameters and continues to rise to about $3 \times 10^6$, and it estimates the effective dimension of the data at between $15$ and $150$; the prediction of the law is then between $10^6$ and $10^7$ parameters, against $10^4$ from the classical count. The source calls this discussion highly speculative, and it names three gaps: the effective dimension of real data is unknown, the noise level has to be read as the error of the difficult part of the problem, and the experiments measure robust generalization error rather than the pair of a training error and a Lipschitz constant that the law relates.

Several limits are stated by [[bubeck2023universal]] itself. The bound is in the Euclidean norm, while the experiments it compares with are for perturbations bounded in the infinity norm; the source expects a variant for the infinity norm but does not prove one. The noise assumption is needed, and the source writes that versions without noise would have to consider the dynamics of learning rather than the representational power of the class. The parameters are assumed to be of polynomial size, and that assumption cannot be dropped: the source builds a three-layer network with one parameter that fits most of a random sample smoothly.

![[Without a bound on the weights the parameter bound fails]]

[[bubeck2023universal]] also notes that the law does not settle the conjecture that started it, for two-layer networks with arbitrarily large weights, and that a run stopped early, once the training error has reached the noise level, does not meet the condition of the law.

## Relation to other ideas

The law is a reason for [[overparameterization]], but a narrow one. It says that a model which is both accurate below the noise level and smooth must be large; it says nothing about a model that is accurate and not smooth, and so nothing about clean accuracy. [[bubeck2023universal]] puts it as scale being necessary for robustness, and it cites the empirical reports that larger networks help robustness far more than they help clean accuracy as the observation that this makes precise.

[[bubeck2023universal]] mentions, among its related work, that a relation between concentration in high dimension and [[adversarial examples]] has been hypothesized before, and it leaves the connection there.

The comparison with [[memorization capacity]] is the shortest statement of the content. Interpolation of $n$ points needs about $n$ parameters, and [[bubeck2023universal]] shows that interpolation with a bounded Lipschitz constant needs about $nd$: the input dimension is the price of smoothness, and it is the same dimension that makes the concentration argument work.

[[bubeck2023universal]] also reads the bound as an improved generalization bound for classes of smooth functions, in its Section 4. The law is therefore also a statement about [[norm-based generalization bounds]], in which the dimension of the inputs, and not only the size of the class, controls what a smooth class can fit.

What the law leaves open is what [[bubeck2023universal]] names as open: a version in the infinity norm, a version without the noise assumption, and the relation between the training error, the Lipschitz constant and the robust generalization error, which the source calls a fantastic open problem.
