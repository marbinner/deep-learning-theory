---
type: definition
kind: procedure
axis: algorithm
summary: "A bandit algorithm that plays at each round the arm with the largest empirical mean plus a confidence bonus of order the square root of log t over its number of plays."
source: "[[bubeck2012regret]]"
locator: "Section 2.2, the definition of (alpha, psi)-UCB and the paragraph after Eq. (8)"
review: draft
---

The **α-UCB algorithm** is a strategy for a [[Stochastic multi-armed bandit (definition)]] with rewards in $[0,1]$ and a parameter $\alpha>0$ (the pseudo-regret bound of Theorem 2.1 is stated for $\alpha>2$). At round $t$ it plays

$$A_t \in \arg\max_{i=1,\dots,N}\left[\hat\mu_{i,k_i(t-1)} + \sqrt{\frac{\alpha \log t}{2 k_i(t-1)}}\right],$$

where $\hat\mu_{i,s}$ is the sample mean of the rewards from the first $s$ plays of arm $i$ and $k_i(t-1)$ is the number of times arm $i$ is played in the first $t-1$ rounds. The bonus added to the sample mean grows with the logarithm of the round and shrinks with the number of plays of the arm.

```quote
We thus consider the following strategy, called $(\alpha,\psi)$-UCB, where $\alpha>0$ is an input parameter: At time $t$, select

$$I_{t}\in\mathop{\mathrm{argmax}}_{i=1,\ldots,K}\left[\widehat{\mu}_{i,T_{i}(t-1)}+\left(\psi^{*}\right)^{-1}\left(\frac{\alpha\ln t}{T_{i}(t-1)}\right)\right]~.$$

[...]

In case of $[0,1]$-valued random variables, taking $\psi(\lambda)=\tfrac{\lambda^{2}}{8}$ in (6) —the Hoeffding’s Lemma— gives $\psi^{*}(\varepsilon)=2\varepsilon^{2}$, which in turns gives the following pseudo-regret bound

[...]

In this important special case of bounded random variables we refer to $(\alpha,\psi)$-UCB simply as $\alpha$-UCB.
```

> [!notation]
> - $\alpha$ — the confidence parameter of the algorithm; the regret bound holds for $\alpha>2$.
> - $\hat\mu_{i,s}$ — the sample mean of the rewards from the first $s$ plays of arm $i$.
> - $s$ — the number of plays of an arm whose sample mean is taken.

## Remarks

- The source defines a general two-parameter UCB family with a convex function `\psi` and writes the confidence bonus as its inverse Legendre transform; for rewards in $[0,1]$ it takes `\psi(\lambda)=\lambda^{2}/8` and `\psi^{*}(\varepsilon)=2\varepsilon^{2}`, which gives the bonus in the definition and the name α-UCB.
- The source writes the number of arms as `K`, the chosen arm as `I_t` and the sample mean as `\widehat{\mu}_{i,s}`; this note writes $N$, $A_t$ and $\hat\mu_{i,s}$.
- The survey does not specify in the text how an arm is treated before its first play; it defines the sample mean only for $s$ plays of the arm.
