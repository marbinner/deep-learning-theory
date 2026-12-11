---
type: assumption
summary: The function class is a smoothly parametrized family of p parameters, each of bounded size, with a Lipschitz dependence of the function on the parameters.
axis: architecture
source: "[[bubeck2023universal]]"
locator: "Theorem 4, assumption 1"
review: draft
---

The function class is $\mathcal{F} = \{f_\theta : \theta \in \mathcal{W}\}$ with $\mathcal{W} \subset \mathbb{R}^p$ of diameter at most $M$, and there is a number $J$ such that

$$\lVert f_{\theta_1} - f_{\theta_2} \rVert_\infty \le J \lVert \theta_1 - \theta_2 \rVert$$

for all $\theta_1, \theta_2 \in \mathcal{W}$. The number $p$ is the number of parameters of the class, counted with weight sharing, so that a parameter tied to several matrix entries counts once.

```quote
The function class can be written as $\mathcal{F}=\{f_{{\boldsymbol{w}}},{\boldsymbol{w}}\in\mathcal{W}\}$ with $\mathcal{W}\subset\mathbb{R}^{p}$, $\mathrm{diam}(\mathcal{W})\leq W$ and for any ${\boldsymbol{w}}_{1},{\boldsymbol{w}}_{2}\in\mathcal{W}$,

$$||f_{{\boldsymbol{w}}_{1}}-f_{{\boldsymbol{w}}_{2}}||_{\infty}\leq J||{\boldsymbol{w}}_{1}-{\boldsymbol{w}}_{2}||.$$
```

> [!notation]
> - $M$ — the bound on the size of the parameters: the diameter of the set $\mathcal{W}$.
> - $J$ — the Lipschitz constant of the parametrization, the map from the parameters to the function.
> - $\mathcal{W}$ — the set of parameter vectors of the class.

## Remarks

- The source writes `W` for the diameter of the parameter set and `w` for the parameter vector; this note writes $M$ and $\theta$, because $W$ is a weight matrix and $w$ a weight vector in the wiki. The source's $J$ is kept.
- The paper's informal statement of the result says that each parameter has size at most a polynomial in $n$ and $d$, and its Section 3 takes $\mathcal{W} = [-M, M]^p$. A bound of that kind is what makes the class a family that a fixed number of parameters describes, and [[without a bound on the weights the parameter bound fails]] shows that some such bound is needed.
- The condition is on the function class, which is the part of the setup that the wiki calls the architecture. It says nothing about how the parameters are found, so a statement that assumes it says nothing about training.
