---
type: definition
kind: procedure
aliases: [Posterior mean estimator, Bayes estimator]
summary: The estimator that predicts a new label by averaging the posterior over the parameters, and the estimator that minimizes the expected squared error over every estimator.
axis: algorithm
source: "[[maillard2024bayes]]"
locator: "Section 2, Equation (4)"
assumes: ["[[Teacher known up to its parameters]]"]
review: draft
---

Let the target be [[teacher known up to its parameters]], with parameters $\theta^\star$ and posterior $\mathbb{P}(\theta \mid \mathcal{D})$ given the training set. The teacher is stochastic: each of its hidden units adds its own noise to the label. The **Bayes-optimal estimator** of the label of a test input $x$ is the mean of the posterior predictive distribution, the network output averaged over the noise of the hidden units and then over the posterior,

$$\hat y_{\mathcal{D}}(x) = \int \mathbb{E}\bigl[ f(x; \theta) \bigr] \, \mathbb{P}(\theta \mid \mathcal{D}) \, \mathrm{d}\theta ,$$

where the inner expectation is over the noise that the hidden units of the teacher add to the label, and the outer one over the posterior of the parameters. The **minimum mean square error** of the estimator is the mean squared gap between the label of a new example and this prediction, over the draw of the target, of the training set and of the test example, rescaled by $m/2$, the number of hidden units of the teacher, and shifted by $-\Delta(2+\Delta)$, the variance of the noise of each, before it is called the minimum mean square error. Nothing is assumed of the cost of computing it; an estimator that runs in polynomial time is a different question.

> [!notation]
> - $\hat y_{\mathcal{D}}(x)$ — the prediction of the estimator on the test input $x$, given the training set $\mathcal{D}$.

```quote
The Bayes-optimal (BO) estimator of the labels for a test sample $\mathbf{x}_{\rm test}$ not seen in the training set $\mathcal{D}$ then involves the average over the posterior distribution as follows (where $\mathbb{E}_{\mathbf{z}}$ denotes the expectation over $z_{1},\cdots,z_{k}$)

$$\hat{y}_{\mathcal{D}}^{\rm BO}(\mathbf{x}_{\rm test})\coloneqq\mathbb{E}\left[y_{\mathrm{test}}\middle|\mathbf{x}_{\mathrm{test}},\mathcal{D}\right]=\int\,\mathbb{E}_{\mathbf{z}}[f_{\mathbf{W}}(\mathbf{x}_{\rm test})]\,\mathbb{P}(\mathbf{W}|\mathcal{D})\,{\rm d}\mathbf{W}\,.
$$

(4)
```

## Remarks

- Averaging over the posterior rather than taking its mode is what makes the estimator the one of least expected squared error: a single draw of the parameters is worse on average than the mean of the draw. At zero noise the inner expectation is the identity, and the estimator is the posterior mean of the network output alone.
- The error the source computes for this estimator is not proved. It follows from its Claim 2, which it derives twice: once by the replica method, which it calls heuristic but exact, and once by a reduction whose last step rests on two conjectures, and whose fully rigorous treatment it leaves to an extended version of the work. [[bayes-optimal error of a quadratic-activation teacher network]] is the result of that derivation and carries `rigor: heuristic` for the same reason.
- The source measures the estimator by its mean squared error on a new example, scaled so that it tends to $1$ with no data and to $0$ when the posterior concentrates on the truth, and then takes the limit of large input dimension.
- The estimator may not be computable. [[maillard2024bayes]] give a polynomial-time algorithm whose error they check against it, and they report that the error reached by randomly initialized gradient descent in the noiseless case is close to twice it.