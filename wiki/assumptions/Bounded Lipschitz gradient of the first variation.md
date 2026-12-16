---
type: assumption
summary: The gradient of the first variation of the measure-valued objective is bounded and Lipschitz jointly in the distribution and the particle parameter, smooth in the parameter, and has jointly continuous gradient.
axis: objective
source: "[[hu2021mean]]"
locator: "Section 2, Assumption 2.7"
review: draft
---

Let $G$ have first variation $V[\rho]$, and write $\nabla V[\rho](\theta)$ for its gradient in the particle parameter (the source's intrinsic derivative). The condition holds if there is a constant $C>0$ such that for all distributions $\rho,\rho'$ with finite second moment and all parameters $\theta,\theta'\in\mathbb{R}^D$,

$$\bigl\lVert\nabla V[\rho](\theta)-\nabla V[\rho'](\theta')\bigr\rVert\le C\bigl(\lVert\theta-\theta'\rVert+W_2(\rho,\rho')\bigr),$$

if $\nabla V[\rho]$ is bounded and the map $\theta\mapsto\nabla V[\rho](\theta)$ is smooth, and if the map $(\rho,\theta)\mapsto\nabla_\theta^2 V[\rho](\theta)$ is jointly continuous.

> [!notation]
> - $G$ — the measure-valued objective.
> - $\rho$ — a probability distribution on the parameter space; primes denote a second distribution.
> - $V$ — the first variation of $G$ at a distribution, with its gradient in the particle parameter written $\nabla V$.
> - $D$ — the dimension of the parameter space of one particle.
> - $C$ — the Lipschitz constant.
> - $W_2$ — the $2$-Wasserstein distance between distributions.

```quote
Assume that the intrinsic derivative $D_{m}F:\mathcal{P}(\mathbb{R}^{d})\times\mathbb{R}^{d}\to\mathbb{R}^{d}$ of the function $F:\mathcal{P}(\mathbb{R}^{d})\to\mathbb{R}$ exists and satisfies the following conditions:

- i)

$D_{m}F$ is bounded and Lipschitz continuous, i.e. there exists $C_{F}>0$ such that for all $x,x\in\mathbb{R}^{d}$ and $m,m^{\prime}\in{\cal P}_{2}(\mathbb{R}^{d})$

$$|D_{m}F(m,x)-D_{m}F(m^{\prime},x^{\prime})|\leq C_{F}\big(|x-x^{\prime}|+{\cal W}_{2}(m,m^{\prime})\big)$$

(2.6)

- ii)

$D_{m}F(m,\cdot)\in\mathcal{C}^{\infty}(\mathbb{R}^{d})$ for all $m\in{\cal P}(\mathbb{R}^{d})$;

- iii)

$\nabla D_{m}F:{\cal P}(\mathbb{R}^{d})\times\mathbb{R}^{d}\rightarrow\mathbb{R}^{d}\times\mathbb{R}^{d}$ is jointly continuous.
```

## Remarks

- The source writes the objective as `F`, the distribution as `m`, the first variation as `\delta F/\delta m`, its gradient as `D_mF`, the Lipschitz constant as `C_F`, and the parameter dimension as `d`; here they are $G$, $\rho$, $V[\rho]$, $\nabla V[\rho]$, $C$, and $D$. The source writes `x,x\in\mathbb{R}^{d}` where it means two parameters; the statement above makes the second parameter $\theta'$.
- This is the Lipschitz-gradient assumption of [[chizat2022mean]], Assumption 1, stated for the first variation, and it is what gives well-posedness and stability of the McKean–Vlasov equation in [[hu2021mean]], Proposition 2.8. It is part of what makes the free-energy dissipation identity hold.
