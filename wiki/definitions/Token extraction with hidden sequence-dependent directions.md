---
type: definition
kind: object
axis: [data, target]
summary: A sequence of Gaussian tokens in which one token at a random position carries a random combination of a few fixed hidden directions, and the label is that token.
source: "[[sagitova2026specialization]]"
locator: "Section II.1, Eqs. (1) and (2)"
review: draft
---

Draw $F$ **hidden directions** $u_1,\dots,u_F\sim\mathcal N(0,I_d/d)$ once. They are the same for every sequence. A sequence of $T$ tokens $z_1,\dots,z_T\in\mathbb R^d$ is then drawn as follows. The position $s^\star$ of the relevant token is uniform on $\{1,\dots,T\}$. The weights $a\in\mathbb R^F$ of the directions are drawn from a distribution $P_a$. The relevant token is $z_{s^\star}\sim\mathcal N(\sum_f a_f u_f, I_d)$ and every other token is $z_s\sim\mathcal N(0,I_d)$, all independent. The label is the relevant token, $y=z_{s^\star}$. The task is **token extraction**: given the sequence, return the relevant token.

```quote
The index $\epsilon$ of the relevant token is first taken uniformly at random over $\{1,\ldots,L\}$. We take weights $\theta\in\mathbb{R}^{F}$ for the hidden directions/features according to a distribution $P_{\theta}$. [...] The goal is, given $X$, to extract the relevant token $y$.
```

> [!notation]
> - $F$ — the number of hidden directions.
> - $u_f$ — the $f$-th hidden direction, a vector in $\mathbb R^d$ of norm close to one.
> - $T$ — the number of tokens of a sequence.
> - $z_s$ — the token at position $s$.
> - $s$ — a position in the sequence, from $1$ to $T$; $s^\star$ is the position of the relevant token.
> - $a$ — the weights of the hidden directions in one sequence, with one entry $a_f$ for each direction.
> - $P_a$ — the distribution of the weights $a$.

## Remarks

- The position and the weights change from sequence to sequence, and the model sees neither. The directions do not change, so they can be learned by training.
- The source uses two distributions $P_a$. In the *flipping spike* with $F=2$ the first weight is a constant and the second is $\pm$ a constant with equal probability. For $F>2$ the same name stands for a signal that is one of the $F$ directions, chosen uniformly, with a fixed strength. In the *non-isotropic Gaussian* the weights are independent, centred and Gaussian, with a different variance for each direction.
- The source writes $d$ as `D`, $T$ as `L`, $u_f$ as `k^*_f`, $a$ as `θ` and $s^\star$ as `ε`.
