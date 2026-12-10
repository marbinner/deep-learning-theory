---
type: assumption
summary: The teacher is known to come from a stated network with a stated prior, and the estimator is the one that minimizes the expected squared error over every estimator.
axis: target
source: "[[maillard2024bayes]]"
locator: "Section 2"
assumes: ["[[Teacher known up to its parameters]]"]
uses: ["[[Bayes-optimal estimator]]"]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

The target is [[teacher known up to its parameters]], with parameters $\theta^\star$. The **Bayes-optimal estimator** is the estimator of the label of a new example that minimizes the expected squared error over every estimator, and the **minimum mean square error** the source reports for it is that error, rescaled and shifted,

$$\mathrm{MMSE} = \lim_{d \to \infty} \; \frac{m}{2} \, \mathbb{E}\left[ \left( y - \hat y_{\mathcal{D}}(x) \right)^2 \right] - \Delta(2+\Delta),$$

over the draw of the target, of the training set and of the test example, with $m$ the number of hidden units of the teacher and $\Delta$ the variance of the noise each of them adds. The estimator may be held to no computational cost; a separate estimator may be required to run in polynomial time.

> [!notation]
> - $\mathrm{MMSE}$ — the minimum mean square error of the source: the least expected squared error of any estimator, rescaled by $m/2$ and shifted by $-\Delta(2+\Delta)$.

```quote
Since we know the law of the dataset $\mathcal{D}$, we can study the Bayes-optimal (BO) estimator, which minimizes the test error over all possible estimators. [...] The Bayes-optimal (BO) estimator of the labels for a test sample $\mathbf{x}_{\rm test}$ not seen in the training set $\mathcal{D}$ then involves the average over the posterior distribution as follows
```

## Remarks

- The condition is about the target and the estimator together: it says both what the labels are and which estimator is being measured, so a statement under it is about the best a learner can do, and not about any particular algorithm.
- The prior must be correct: the teacher is drawn from the distribution the learner assumes. A learner that assumes another distribution is not Bayes optimal for the problem, and the error it reaches is not a limit.
- The source measures the error with a scaling that makes it tend to $1$ with no data and to $0$ when the posterior concentrates on the truth, and takes the limit of large input dimension with the width extensive and the sample count quadratic. The two factors of the formula above are what do that: the source says so, and adds that the same quantity is the minimum mean square error of the matrix estimation task it reduces the problem to.