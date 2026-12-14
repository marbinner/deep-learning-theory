---
type: assumption
aliases: [Proportional limit, Proportional regime]
summary: The number of samples and the sizes of the model grow to infinity together, with their ratios converging to constants.
axis: regime
source: "[[hastie2022surprises]]"
locator: "Section 2.4"
frameworks: ["[[High-dimensional asymptotics]]"]
review: draft
---

The number of training samples and the size of the model go to infinity together, and their ratio converges to a finite positive constant. For a model with $p$ parameters, $n, p \to \infty$ with

$$\frac{p}{n} \to \gamma \in (0, \infty).$$

```quote
We consider an asymptotic setup where $n,p\to\infty$, in such a way that $p/n\to\gamma\in(0,\infty)$. Recall that when $\gamma<1$, we call the problem underparametrized; when $\gamma>1$, we call it overparametrized.
```

> [!notation]
> - $\gamma$ — the limit of $p/n$: the ratio of parameters to samples.
> - $\psi$ — the limit of $d/p$ in the three-size limit of Theorem 8 of [[hastie2022surprises]]: the ratio of input dimension to parameters.
> - $\psi_1$ — the limit of $m/d$: the ratio of features to input dimensions.
> - $\psi_2$ — the limit of $n/d$: the ratio of samples to input dimensions.
> - $\alpha$ — the ratio of samples to the square of the input dimension, $n/d^2$, for a model whose sample count grows quadratically: the sample complexity.

## Remarks

- The case $\gamma < 1$ is called underparameterized and the case $\gamma > 1$ overparameterized.
- The version with more than one size is Assumption 2 of [[mei2022generalization]], who write `N` for the number of features: with an input dimension $d$ and $m$ features, $m/d \to \psi_1$ and $n/d \to \psi_2$, with $\psi_1, \psi_2 \in (0, \infty)$. [[hastie2022surprises]] state this two-size limit in Section 2.4 and no other; their Section 8 takes a limit of its own, $n,p,d\to\infty$ with $p/n\to\gamma$ and $d/p\to\psi$, for the nonlinear features of Theorem 8, where $d$ is the width of the random first layer of that model and not the number of features.
- [[maillard2024bayes]] take a fourth limit, in which the width of a one-hidden-layer network grows like $d$ and the number of samples grows like $d^2$, with the two ratios $n/d^2$ and $m/d$ both converging; that limit is [[width and sample count quadratic]], which this note does not imply.
