---
type: assumption
summary: The loss of every expert at every round is bounded in absolute value by the same constant.
axis: objective
source: "[[orabona2019online]]"
locator: "Section 6.8"
uses: ["[[Exponential weights]]"]
review: draft
---

There is a constant $L_\infty > 0$ such that, at every round $t = 1, \dots, T$ and for every expert $i \in \{1, \dots, N\}$,

$$\lvert \ell_t(i) \rvert \le L_\infty ,$$

where $\ell_t(i)$ is the loss of expert $i$ at round $t$. Equivalently, the loss vector of the round has infinity norm at most $L_\infty$.

```quote
For example, assume that $\|\boldsymbol{g}_{t}\|_{\infty}\leq L_{\infty}$ for all $t$.
Then, using the EG algorithm from Section 6.6, we obtain the following update rule

$$x_{t+1,j}=\frac{x_{t,j}\exp(-\eta g_{t,j})}{\sum_{i=1}^{d}x_{t,i}\exp(-\eta g_{t,i})},\ j=1,\dots,d,$$

where setting $\boldsymbol{x}_{1}=[1/d,\dots,1/d]$ and $\eta=\frac{\sqrt{2\ln d}}{L_{\infty}\sqrt{T}}$. For such algorithm, the regret will be

$$\mathbb{E}[\operatorname{Regret}_{T}(\boldsymbol{e}_{i})]\leq\frac{\sqrt{2}}{2}L_{\infty}\sqrt{T\ln d},\ \forall\boldsymbol{e}_{i}~.$$
```

> [!notation]
> - $L_\infty$ — the bound on the absolute value of every expert's loss at every round.
> - $N$ — the number of experts.

## Remarks

- The source writes the number of experts as `d` and the loss of the experts at step $t$ as the vector `g_t`; this note writes $N$ for the number of experts, because the wiki reserves $d$ for the input dimension, and writes $\ell_t(i)$ for the coordinate of the loss vector.
- The bound is on losses, not gradients: the losses of the experts need not be smooth or convex in any parameter, as in the randomized setting of [[Exponential weights]].
- The source states this bound at the start of the derivation of the exponential-weights guarantee, which is [[Exponential weights have square-root regret against the best expert]].
