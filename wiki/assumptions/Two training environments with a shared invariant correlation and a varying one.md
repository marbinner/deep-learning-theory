---
type: assumption
summary: The training data come from two or more environments that share one invariant correlation between the label and a latent variable while the correlation of a second, spurious variable varies across environments.
axis: data
source: "[[arjovsky2019invariant]]"
locator: "Section 2, Example 1"
review: draft
---

The data are collected in distinct training environments $e \in \mathcal{E}_{\text{tr}}$, each a set of examples drawn i.i.d. from a distribution $P(X^e, Y^e)$, and the goal is a predictor that performs well across all environments $\mathcal{E}_{\text{all}} \supset \mathcal{E}_{\text{tr}}$. The environments vary the structural equations of the variables: in [[arjovsky2019invariant]]'s Example 1,

$$X_1 \leftarrow \mathcal{N}(0, \sigma^2), \qquad Y \leftarrow X_1 + \mathcal{N}(0, \sigma^2), \qquad X_2 \leftarrow Y + \mathcal{N}(0, 1),$$

with the training environments replacing $\sigma^2$ by different values. The correlation between $X_1$ and $Y$ is the invariant one: the regression of $Y$ on $X_1$ alone has coefficients that do not depend on the environment. The correlation of $X_2$ — an effect of $Y$, and so of $X_1$ — varies with the environment, and a predictor that uses $X_2$ exploits a correlation that does not hold in a new environment.

```quote
First, we could merge the data from all the training environments and learn a predictor that minimizes the training error across the pooled data, using all features. [...] This is the ubiquitous Empirical Risk Minimization (ERM) principle. [...] In this example, ERM would grant a large positive coefficient to $X_2$ if the pooled training environments lead to large $\sigma^{2}(e)$ (as in our example), departing from invariance.
```

> [!notation]
> - $\mathcal{E}_{\text{tr}}$ — the set of training environments; $\mathcal{E}_{\text{all}}$ the set of all environments, seen and unseen.
> - $\mathcal{E}$ — the set of environments of the source: the different conditions under which the same pair of variables was measured.
> - $P(X^e, Y^e)$ — the joint distribution of inputs and label in environment $e$.
> - $e$ — the index of an environment.
> - $Y$ — the label of an example in the source's notation; the wiki writes a label $y$, and the source writes the random variable $Y$.

## Remarks

- The condition is the setting in which a shortcut exists as a matter of the data: the correlation of $X_2$ with $Y$ is a correlation that the data itself breaks when the environment changes, so no amount of i.i.d. testing can tell it from the invariant correlation.
- The source's motivation is the same as the one on the [[Shortcut learning]] page: a model trained on pooled environments absorbs the varying correlation and fails on a new one.
- [[Invariant risk minimization fixes the Colored MNIST shortcut]] and [[A representation invariant across enough training environments is invariant across all environments]] state their results under a version of this condition; the Colored MNIST experiment instantiates it with two training environments in which the colour id differs from the label with probability $0.2$ and $0.1$ — so the colour matches the label with probability $0.8$ and $0.9$ — and a test environment in which the probability is $0.9$, reversing the correlation.