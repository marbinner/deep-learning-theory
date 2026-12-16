---
type: result
summary: "With N experts and losses bounded in absolute value by L∞, exponential weights with step size sqrt(2 log N) over L∞ sqrt(T) has expected regret at most sqrt(2)/2 times L∞ sqrt(T log N) against every expert."
rigor: proved
kind: theorem
provenance: published
source: "[[orabona2019online]]"
locator: "Section 6.8, bound after Equation (6.12)"
assumes: ["[[Exponential weights]]", "[[Bounded expert losses]]", "[[Uniform initial probability vector]]"]
independent-of: [data, target, architecture, regime]
uses: ["[[Online convex optimization]]", "[[Regret of an online optimizer]]"]
shows: []
quantity: ["[[Regret of an online optimizer]]"]
about: ["[[Online learning and regret]]"]
review: draft
---

Let there be $N$ experts and suppose that at every round $t$ each expert $i$ incurs a loss $\ell_t(i)$ with $\lvert \ell_t(i) \rvert \le L_\infty$ ([[Bounded expert losses]]). Run [[Exponential weights]], which starts from the uniform probability vector over the experts, with learning rate

$$\eta = \frac{\sqrt{2 \log N}}{L_\infty \sqrt{T}} ,$$

drawing expert $i_t$ with probability $q_{t,i_t}$ at round $t$ and paying $\ell_t(i_t)$. Then for every fixed expert $i \in \{1, \dots, N\}$, the expected [[Regret of an online optimizer|regret]] against that expert satisfies

$$\mathbb{E}\!\left[\sum_{t=1,\dots,T} \ell_t(i_t) - \sum_{t=1,\dots,T} \ell_t(i)\right] \le \frac{\sqrt{2}}{2} \, L_\infty \sqrt{T \log N} .$$

The expectation is over the random draws of the algorithm; the losses may be chosen adversarially as long as the loss at round $t$ is fixed before the draw of $i_t$ is revealed.

```quote
For example, assume that $\|\boldsymbol{g}_{t}\|_{\infty}\leq L_{\infty}$ for all $t$.
Then, using the EG algorithm from Section 6.6, we obtain the following update rule

$$x_{t+1,j}=\frac{x_{t,j}\exp(-\eta g_{t,j})}{\sum_{i=1}^{d}x_{t,i}\exp(-\eta g_{t,i})},\ j=1,\dots,d,$$

where setting $\boldsymbol{x}_{1}=[1/d,\dots,1/d]$ and $\eta=\frac{\sqrt{2\ln d}}{L_{\infty}\sqrt{T}}$. For such algorithm, the regret will be

$$\mathbb{E}[\operatorname{Regret}_{T}(\boldsymbol{e}_{i})]\leq\frac{\sqrt{2}}{2}L_{\infty}\sqrt{T\ln d},\ \forall\boldsymbol{e}_{i}~.$$
```

> [!notation]
> - $N$ — the number of experts.
> - $L_\infty$ — the bound on the absolute value of every expert's loss at every round.
> - $q_t$ — the probability vector over the $N$ experts at round $t$; $q_{t,i}$ is its $i$-th coordinate.
> - $T$ — the number of steps of the run.

## Proof

The source proves the guarantee in Section 6.8 by applying the exponential-gradient update, an instance of [[Online convex optimization]] on the probability simplex with the negative entropy regularizer, and substituting $\eta = \sqrt{2 \log N}/(L_\infty \sqrt{T})$ into the resulting regret bound. The randomization makes the discrete choice of expert convex: selecting expert $i$ with probability $q_{t,i}$ has expected loss $\sum_i q_{t,i} \ell_t(i)$, so the online algorithm can be analysed over the simplex (Section 6.8 and Algorithm 3 of the source).

## Remarks

- The guarantee is in expectation and compares with the best single expert fixed in hindsight, not with a sequence of experts that changes over time.
- The dependence on the number of experts is logarithmic, $\sqrt{\log N}$, and the dependence on the horizon is $\sqrt{T}$. The step size knows the horizon $T$ and the bound $L_\infty$.
- Without randomization the adversary can force linear regret even with two experts, by giving the chosen expert loss one and the other loss zero in every round (Section 6.8 of the source); randomization is what makes the guarantee possible.
- The uniform initial probability vector is part of [[Exponential weights]]; the source chooses it because it minimizes the negative entropy and gives the term of order $\log N$ in the bound (Section 6.8).
- The source writes the number of experts as `d` and the loss of expert $j$ at step $t$ as `g_{t,j}`; this note writes $N$ and $\ell_t(j)$, as the wiki reserves $d$ for the input dimension.
