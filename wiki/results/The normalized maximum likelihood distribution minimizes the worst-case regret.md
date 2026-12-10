---
type: result
summary: Among all distributions on samples, the normalized maximum likelihood distribution has the smallest worst-case regret, and that smallest regret is the stochastic complexity of the model.
rigor: proved
kind: theorem
provenance: published
source: "[[grunwald2019minimum]]"
locator: "Section 2.4, Eq. (25)"
assumes: ["[[Finite stochastic complexity]]"]
independent-of: [target, architecture, initialization, objective, algorithm, regime]
quantity: ["[[Stochastic complexity]]"]
uses: ["[[Universal distribution]]", "[[Stochastic complexity]]"]
review: draft
---

Let $\mathcal{M} = \{q_\theta : \theta \in \Lambda\}$ be a statistical model over samples $z^n$ of length $n$ with [[finite stochastic complexity]], and for a distribution $u$ on $\mathcal{Z}^n$ let its regret on a sample be

$$\operatorname{REG}(u, z^n) = -\log u(z^n) - \min_{\theta \in \Lambda} \bigl( -\log q_\theta(z^n) \bigr) ,$$

the excess of its code length over the code length of the best distribution of the model on that sample. Then every distribution $u$ on $\mathcal{Z}^n$ satisfies

$$\max_{z^n \in \mathcal{Z}^n} \operatorname{REG}(u, z^n) \ \ge \ \operatorname{comp}(\mathcal{M}) ,$$

and the [[Normalized maximum likelihood distribution]] attains equality. The smallest worst-case regret over all distributions on samples is therefore the [[Stochastic complexity]] of the model, and the normalized maximum likelihood distribution is the unique distribution that attains it.

```quote
But what does ‘tend’ mean here? One strict way to implement the idea is to require (24) to be small in the worst case — one looks for the distribution $\bar{p}$ achieving

$$\min_{\bar{p}}\max_{z^{n}\in{\cal Z}^{n}}\text{\sc REG}(\bar{p},z^{n}),$$

(25)

where the minimum is over all probability distributions on ${\cal Z}^{n}$. But comparing (24) and (25) with
(13), using that $-\log$ is strictly decreasing, we see that the $\bar{p}$ achieving (25) is just the NML distribution with $v\equiv 1$, which was already our ‘favourite’ distribution to use in MDL model comparison any way! And, just like before, if (25) has no solution, we may add a $-\log v$ luckiness term to (24) so as to regularize the problem, and then the optimal prediction strategy will be given by ${p}^{\text{\sc nml}}_{{v}}$. We also see that with $v\equiv 1$, $\text{\sc comp}({\cal M},v)$ is equal to the minimax regret (25); and with nonuniform $v$, $\text{\sc comp}({\cal M})$ will become equal to the minimax luckiness regret, i.e. (24) with a $-\log v$ term added.
```

> [!notation]
> - $\operatorname{REG}(u, z^n)$ — the regret of the distribution $u$ on the sample $z^n$: its code length minus that of the best distribution of the model.

## Proof

The source states the result in Section 2.4 and derives it from the fitness-ratio argument of Section 2.1, Eq. (13); it does not reproduce a separate proof, and refers to Grünwald (2007) for the details of the classical universal distributions.

## Remarks

- The statement is about codes, not about a learning algorithm: it says which distribution on samples is the best stand-in for a model in the worst case, and it holds for every sample size, so it names no condition on the regime.
- The source obtains the same conclusion from two directions, the fitness ratio of Section 2.1 and the regret of Section 2.4, and notes that they are the same variational problem with the sign of the logarithm reversed.
- With a nonuniform luckiness function the smallest worst-case luckiness regret — the regret with a $-\log v$ term added — is the stochastic complexity with that function, and the distribution attaining it is the corresponding normalized maximum likelihood distribution.
- The result holds for no model system or architecture: it is a statement about statistical models and their codes, and the models it applies to are named by the results that use it.
