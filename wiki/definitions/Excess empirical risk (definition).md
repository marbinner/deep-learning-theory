---
type: definition
kind: quantity
summary: The expected difference between the total loss of an algorithm's output on the training sample and the smallest total loss over the set the parameters are optimized in.
source: "[[bassily2014private]]"
locator: "Section 1, Eq. (1)"
review: draft
---

The **excess empirical risk** of an algorithm on a training sample $S$ of $n$ examples is the expected difference between the total loss of its output on the sample and the smallest total loss over the convex set $\mathcal{C}$ in which the parameters are optimized:

$$\mathbb{E}\left[\sum_{i=1}^{n} \ell\bigl(f(x_i; \hat\theta), y_i\bigr) - \min_{\theta \in \mathcal{C}} \sum_{i=1}^{n} \ell\bigl(f(x_i; \theta), y_i\bigr)\right],$$

where $\hat\theta$ is the output of the algorithm and the expectation is over the algorithm's own randomness alone. It is zero when the algorithm returns a minimizer of the empirical risk and positive otherwise; it is the part of the empirical risk that is due to the algorithm rather than to the data.

```quote
We measure the success of our algorithms by the worst-case (over inputs) expected excess empirical risk, namely

$$\mathbb{E}(\mathcal{L}(\hat{\theta};\mathcal{D})-\mathcal{L}(\theta^{*};\mathcal{D})),$$

where $\hat{\theta}$ is the output of the algorithm, $\theta^{*}=\arg\min_{\theta\in\mathcal{C}}\mathcal{L}(\theta;\mathcal{D})$ is the true minimizer, and the expectation is only over the coins of the algorithm.
```

> [!notation]
> - $\mathcal{C}$ — the convex set over which the parameters are optimized.

## Remarks

- The source writes the empirical objective as a sum over the data, $\mathcal{L}(\theta;\mathcal{D}) = \sum_i \ell(\theta; d_i)$, and its excess is the quantity above. The wiki writes $\hat R$ for the average empirical risk, so this quantity is $n$ times the excess of $\hat R$.
- The expectation is over the algorithm's randomness only, not over the draw of the sample. The source calls the worst case over datasets the excess risk, and its lower bounds hold for a dataset that exists.
- This is a quantity, so it has no `axis`. It is measured in a setup; it does not restrict one.
- It is not the same as the excess population risk, which is the difference between the population risk of the output and the smallest population risk. A bound on the excess empirical risk does not by itself bound the generalization error.
