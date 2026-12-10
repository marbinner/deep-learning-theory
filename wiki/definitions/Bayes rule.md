---
type: definition
kind: object
aliases: [Bayes' rule, Bayes theorem, Bayesian update]
summary: The identity that turns the prior and the likelihood of the training sample into the posterior, with the marginal likelihood as its normalizing constant.
source: "[[arbel2023primer]]"
locator: "Section 3.1, Equation (4)"
uses: ["[[Bayes predictive distribution]]", "[[Bayesian free energy]]"]
review: draft
---

Let the parameters $\theta$ of a model take values in a parameter space and let $\varrho(\theta)$ be a prior density on them, and let the training sample $S$ of $n$ examples have the likelihood $\mathbb{P}(S \mid \theta)$ under the model at $\theta$. The **Bayes rule** states that the posterior density of the parameters given the sample is the prior times the likelihood divided by the marginal likelihood,

$$\mathbb{P}(\theta \mid S) = \frac{\varrho(\theta) \, \mathbb{P}(S \mid \theta)}{\mathbb{P}(S)}, \qquad \mathbb{P}(S) = \int \varrho(\theta) \, \mathbb{P}(S \mid \theta) \, \mathrm{d}\theta ,$$

where the marginal likelihood $\mathbb{P}(S)$ is a number that does not depend on $\theta$, so the rule is often written as posterior proportional to prior times likelihood. The numerator is the joint density of the parameters and the sample, so the rule is the conditional density of the parameters given the sample read off the product rule of probability; the marginal likelihood is its normalizing constant, and it is the quantity whose logarithm is the [[Bayesian free energy]].

```quote
The prior and the model are combined with Bayes’ rule to yield the posterior distribution $p(\bm{w}|\mathcal{D})$ as follows:

$$p(\bm{w}|\mathcal{D})=\frac{p(\bm{w})p(\mathcal{D}|\bm{w})}{p(\mathcal{D})}.$$

(4)

The normalizing constant $p(\mathcal{D})$ in Bayes’ rule is called the model evidence or marginal likelihood. [...] It can be computed by integrating over all possible values of $\bm{w}$:

$$p(\mathcal{D})=\int p(\mathcal{D}|\bm{w})p(\bm{w})\mathrm{d}\bm{w}.$$
```

## Remarks

- The source writes the parameters as `w` and the dataset as `\mathcal{D}`; this wiki writes the parameter $\theta$ and the sample $S$, and the prior $\varrho(\theta)$, as in [[Bayes predictive distribution]] and [[Bayesian free energy]].
- The rule fixes the posterior once a prior, a likelihood and a sample are given; it says nothing about how the prior was chosen, and the source notes that it provides no hint about what the beliefs should be (Section 3.2).
- The marginal likelihood is intractable for a model with many parameters, which is why the posterior is approximated rather than computed ([[Laplace approximation]] and the framework of [[Bayesian deep learning]]).
- The posterior of the parameters gives the [[Bayes predictive distribution]] of a new label by averaging the likelihood over it.
