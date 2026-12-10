---
type: result
summary: For every (epsilon, delta)-differentially private algorithm some dataset and Lipschitz convex loss have excess empirical risk of order the smaller of the sample size and the square root of the dimension over the privacy parameter.
rigor: proved
kind: theorem
provenance: published
source: "[[bassily2014private]]"
locator: "Theorem 5.3"
assumes: ["[[Differential privacy (definition)]]", "[[Lipschitz loss in the parameters]]", "[[Convex loss in the parameters]]"]
independent-of: ["data", "target", "initialization", "regime"]
quantity: "[[Excess empirical risk (definition)]]"
about: ["[[Differential privacy and memorization]]"]
review: draft
---

Let the training objective be the sum of a loss over the training examples, minimized over the unit ball in the parameter space, and let the algorithm be $(\varepsilon,\delta)$-differentially private with $\delta = o(1/n)$. Then there is a dataset of $n$ examples in $\{-\frac{1}{\sqrt{p}}, \frac{1}{\sqrt{p}}\}^p$ and a convex, Lipschitz loss on it — the negative inner product of the parameter with the sum of the data points — such that, with probability at least $1/3$ over the algorithm's randomness, the excess empirical risk is

$$\Omega\left(\min\left(n, \frac{\sqrt{p}}{\varepsilon}\right)\right).$$

Once $n$ is larger than $\sqrt{p}/\varepsilon$, the bound no longer falls with the number of examples: it is of order $\sqrt{p}/\varepsilon$ whatever $n$ is.

```quote
Let $n,p\in\mathbb{N}$, $\epsilon>0$, and $\delta=o(\frac{1}{n})$. For every $(\epsilon,\delta)$-differentially private algorithm (whose output is denoted by $\theta^{priv}$), there is a dataset $\mathcal{D}=\{d_{1},\ldots,d_{n}\}\subseteq\{-\frac{1}{\sqrt{p}},\frac{1}{\sqrt{p}}\}^{p}$ such that, with probability at least $1/3$ (over the algorithm random coins), we must have

$$\mathcal{L}(\theta;\mathcal{D})-\mathcal{L}(\theta^{*};\mathcal{D})=\Omega\left(\min\left(n,\sqrt{p}/\epsilon\right)\right)$$

where $\theta^{*}=\frac{\sum_{i=1}^{n}d_{i}}{\|\sum_{i=1}^{n}d_{i}\|_{2}}$ is the minimizer of $\mathcal{L}(.;\mathcal{D})$ over $\mathbb{B}$ and $\mathcal{L}$ is given by (4).
```

## Proof

In the source, Section 5.1. The loss is linear, the negative inner product of the parameter with the sum of the data points over the unit ball, so its excess risk at an output $\hat\theta$ is proportional to the squared distance between $\hat\theta$ and the direction of that sum. A private algorithm that had a smaller excess risk would therefore estimate the mean of the data points in $\ell_2$ distance to within a smaller error than the source's Lemma 5.1 allows for any $(\varepsilon,\delta)$-differentially private algorithm on data from the hypercube, and the two statements contradict each other.

## Remarks

- The theorem is a lower bound for a worst-case dataset, not for a fixed distribution: it says that for every private algorithm some dataset is hard, so it does not say that a private algorithm does badly on the dataset in hand.
- It bounds the excess empirical risk, not the generalization error. The source's Appendix F derives generalization bounds separately and reports that they do not always match its lower bounds.
- The source proves the bound for linear losses, which are convex and Lipschitz, so it applies to every class of losses that contains them, including the Lipschitz convex losses of the statement.
- The source's table also gives the matching upper bound $\tilde O(\sqrt{p}/\varepsilon)$ for a noisy gradient descent, so the dependence on $p$ and $\varepsilon$ is tight up to logarithmic factors.
- The statement is about an abstract convex set of parameters and names no model system or architecture; its page records that under "Warnings that remain".
