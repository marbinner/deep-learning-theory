---
type: definition
kind: procedure
summary: A randomized algorithm for learning with expert advice that draws an expert with probability proportional to its weight and multiplies the weights by the exponential of the negative loss.
axis: algorithm
aliases: [Hedge, Exponential weights algorithm]
source: "[[orabona2019online]]"
locator: "Section 6.8, Algorithm 3 and the update after Equation (6.12)"
review: draft
---

**Exponential weights** (also called Hedge) is the randomized online procedure for learning with $N$ experts that keeps a probability vector $q_t$ over the experts, starts from the uniform distribution $q_1 = (1/N, \dots, 1/N)$, and at round $t$ draws an expert $i_t$ with $\mathbb{P}(i_t = i) = q_{t,i}$ and pays $\ell_t(i_t)$; after observing all experts' losses it updates

$$q_{t+1,j} = \frac{q_{t,j} \exp\bigl(-\eta \, \ell_t(j)\bigr)}{\sum_{i=1}^N q_{t,i} \exp\bigl(-\eta \, \ell_t(i)\bigr)}, \qquad j = 1, \dots, N ,$$

where $\eta > 0$ is the learning rate.

```quote
For example, assume that $\|\boldsymbol{g}_{t}\|_{\infty}\leq L_{\infty}$ for all $t$.
Then, using the EG algorithm from Section 6.6, we obtain the following update rule

$$x_{t+1,j}=\frac{x_{t,j}\exp(-\eta g_{t,j})}{\sum_{i=1}^{d}x_{t,i}\exp(-\eta g_{t,i})},\ j=1,\dots,d,$$

where setting $\boldsymbol{x}_{1}=[1/d,\dots,1/d]$ and $\eta=\frac{\sqrt{2\ln d}}{L_{\infty}\sqrt{T}}$. For such algorithm, the regret will be

$$\mathbb{E}[\operatorname{Regret}_{T}(\boldsymbol{e}_{i})]\leq\frac{\sqrt{2}}{2}L_{\infty}\sqrt{T\ln d},\ \forall\boldsymbol{e}_{i}~.$$
```

> [!notation]
> - $N$ — the number of experts.
> - $q_t$ — the probability vector over the $N$ experts at round $t$; $q_{t,i}$ is its $i$-th coordinate.
> - $T$ — the number of steps of the run.

## Remarks

- The source writes the number of experts as `d`, the loss of expert $j$ at step $t$ as `g_{t,j}`, and the probability vector as `\boldsymbol{x}_t`; this note writes $N$ for the number of experts, because the wiki reserves $d$ for the input dimension, and writes $\ell_t(j)$ for the loss.
- The randomization is essential: without it an adversary can force linear regret on two experts by giving the chosen expert loss one and the other loss zero in every round (Section 6.8 of the source). With randomization the problem becomes convex when the probability vector is allowed to range over the simplex (Section 6.8).
- The source also calls the algorithm the exponential-gradient (EG) algorithm and describes it as an instance of online mirror descent with the negative entropy; [[Exponential weights have square-root regret against the best expert]] gives its regret guarantee under bounded losses.
