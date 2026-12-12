---
type: assumption
summary: "The label is a linear function of latent variables plus noise independent of them, and the observed inputs are a linear scramble of those latent variables: the setting of Theorem 9 of the source."
axis: target
source: "[[arjovsky2019invariant]]"
locator: "Theorem 9"
review: draft
---

The label $y$ of an example is

$$y = z_1^\top \gamma + \xi, \qquad \mathbb{E}[\xi] = 0, \qquad \xi \perp z_1,$$

where $z_1$ is a latent variable of dimension $c$, $\gamma$ a fixed coefficient vector, and $\xi$ a noise term independent of $z_1$. The observed inputs are a linear scramble of $z_1$ and of a second latent variable $z_2$, which may be arbitrarily correlated with $z_1$ and with $\xi$: $x = M(z_1, z_2)$ for a matrix $M$ whose $z_1$ block is invertible, that is, some matrix recovers $z_1$ from $x$.

```quote
Assume that $Y^{e}$ $=Z_{1}^{e}\cdot\gamma+\epsilon^{e},\quad Z^{e}_{1}\perp\epsilon^{e},\quad\mathbb{E}[\epsilon^{e}]=0,$ $X^{e}$ $=S(Z^{e}_{1},Z^{e}_{2}).$ Here, $\gamma\in\mathbb{R}^{c}$, $Z_{1}^{e}$ takes values in $\mathbb{R}^{c}$, $Z_{2}^{e}$ takes values in $\mathbb{R}^{q}$, and $S\in\mathbb{R}^{d\times(c+q)}$. Assume that the $Z_{1}$ component of $S$ is invertible: that there exists $\tilde{S}\in\mathbb{R}^{c\times d}$ such that $\tilde{S}\left(S(z_{1},z_{2})\right)=z_{1}$, for all $z_{1}\in\mathbb{R}^{c},z_{2}\in\mathbb{R}^{q}$.
```

> [!notation]
> - $z_1$, $z_2$ — the latent variables of an environment: $z_1$ carries the signal for the label, $z_2$ is a second latent variable of any dimension.
> - $\gamma$ — the coefficient vector of the latent variable $z_1$ in the label.
> - $\xi$ — the noise of the label, independent of $z_1$.
> - $c$ — the dimension of the latent variable $z_1$.
> - $q$ — the dimension of the second latent variable $z_2$.
> - $M$ — the matrix that scrambles the latent variables into the observed inputs.

## Remarks

- The source states this as the hypothesis of its Theorem 9, for every environment, and writes it with an environment superscript on the label and the latent variables; this note drops the superscript, which the theorem reads at every environment, and calls the scramble $M$ because the wiki reserves $S$ for the training sample.
- The noise may be correlated with $z_2$: a particular instance is when $z_1$ is the cause of the label, $z_2$ an effect, and the observed inputs contain both causes and effects, so that empirical risk minimization on all the inputs absorbs the correlation with $z_2$.
- The case $M \neq I$ is what the source calls a scrambled setup: the causal relations live on latent variables that a representation has to recover.
- The same assumptions of linearity, centered noise and independence appear in the Invariant Causal Prediction theorem that the source's Theorem 9 extends.