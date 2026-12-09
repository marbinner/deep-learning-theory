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

When the model has more than one size, such as an input dimension $d$ and a number of features $m$, every ratio converges: $m/d \to \psi_1$ and $n/d \to \psi_2$, with $\psi_1, \psi_2 \in (0, \infty)$.

> [!notation]
> - $\gamma$ — the limit of $p/n$: the ratio of parameters to samples.
> - $\psi_1$ — the limit of $m/d$: the ratio of features to input dimensions.
> - $\psi_2$ — the limit of $n/d$: the ratio of samples to input dimensions.

## Remarks

- The case $\gamma < 1$ is called underparameterized and the case $\gamma > 1$ overparameterized.
- The version with three sizes is Assumption 2 of [[mei2022generalization]], who write `N` for the number of features.
