---
type: definition
kind: object
summary: A single distribution over samples that stands for a whole statistical model, assigning high probability to a sample whenever some distribution in the model does.
source: "[[grunwald2019minimum]]"
locator: "Section 2"
review: draft
---

A **universal distribution** relative to a statistical model $\mathcal{M} = \{q_\theta : \theta \in \Lambda\}$ is a single distribution $u$ on samples $z^n$ of length $n$ from an outcome space $\mathcal{Z}$ that is used in place of the model. A model is compared with another by the sum of the code length of its index and the code length of the data under its universal distribution, and the model with the smaller sum is preferred; when the model indices have equal code length, this is the model whose universal distribution assigns the larger probability to the data. The **code length** of a sample under $u$ is $-\log u(z^n)$, in nats; a universal distribution is also called a universal code, because by the Kraft inequality a distribution on samples and a lossless code for them are the same thing.

```quote
MDL is best explained by starting with one of its prime applications, model comparison — we will generalize to prediction and estimation later, in Section 2.3 and 2.4. Assume then that we are given a finite or countably infinite collection of statistical models ${\cal M}_{1},{\cal M}_{2},\ldots$, each consisting of a set of probability distributions. The fundamental idea of MDL is to associate each ${\cal M}_{\gamma}$ with a single distribution $\bar{p}_{\gamma}$, often called a universal distribution relative to ${\cal M}_{\gamma}$. We call the minus-log-likelihood $-\log\bar{p}_{\gamma}(Z^{n})$ the code length of data $Z^{n}$ under universal code $\bar{p}_{\gamma}$.
```

> [!notation]
> - $\mathcal{M}$ — a statistical model: a family of distributions over samples.
> - $\mathcal{Z}$ — the outcome space that one data point is drawn from.
> - $z$ — one outcome, an element of $\mathcal{Z}$; $z^n$ is a sample of $n$ outcomes.
> - $q_\theta$ — the distribution of the model with parameter $\theta$.
> - $\Lambda$ — the parameter space of the model.
> - $u$ — a universal distribution: one distribution over samples standing for a whole model, with $u(z^n)$ the probability or density it assigns to the sample $z^n$.
> - $\gamma$ — the index of a model in the collection being compared.

## Remarks

- The source writes the distributions of a model as `p_θ` and the universal distribution as `\bar{p}_γ`; here they are $q_\theta$ and $u$, because $p$ is the number of parameters and a bar marks an average in this wiki.
- A universal distribution is not in the model in general: a mixture of the distributions of $\mathcal{M}$ is not one of them, and the source calls estimation with it improper for that reason.
- Which universal distribution to use is settled by two further definitions: the normalized maximum likelihood distribution is the one with the smallest worst-case regret, and the stochastic complexity is the size of that regret.
