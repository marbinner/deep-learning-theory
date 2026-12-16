---
type: assumption
summary: The per-example margin loss is differentiable, decreasing with an exponential tail, and has a locally Lipschitz derivative.
axis: objective
source: "[[wang2022does]]"
locator: "Assumptions 2 and 3(D)"
review: draft
---

The per-example margin loss $\psi$ of the linear classifier is differentiable and decreasing, satisfies $\lim_{z\to\infty}\psi(z) = \lim_{z\to\infty}\psi'(z) = 0$ and $\limsup_{z\to-\infty}\psi'(z) < 0$, is close to an exponential loss for large positive margin with positive constants $c, a, \mu_+, \mu_-, z_+, z_-$ such that

$$-\psi'(z) \le c (1 + \mathrm{e}^{-\mu_+ z}) \mathrm{e}^{-a z} \quad (z > z_+), \qquad -\psi'(z) \ge c (1 - \mathrm{e}^{-\mu_- z}) \mathrm{e}^{-a z} \quad (z > z_-),$$

and its derivative is locally Lipschitz: for every $s_0 \in \mathbb{R}$ there is $C_{s_0} > 0$ with $|\psi'(z) - \psi'(z')| \le C_{s_0} |z - z'|$ for all $z, z' \ge s_0$.

```quote
#### Assumption 2 (Exponential-tailed Loss) .

The individual loss $\ell$ is exponential-tailed, i.e.,

[...]

Differentiable and monotonically decreasing to zero, with its derivative converging to zero at positive infinity and to non-zero at negative infinity, i.e., $\lim_{x\rightarrow\infty}\ell(x)$ $=\lim_{x\rightarrow\infty}\ell^{\prime}(x)=0$, $\varlimsup_{x\rightarrow-\infty}\ell^{\prime}(x)<0$, and $\ell^{\prime}(x){<}0$, $\forall x\in\mathbb{R}$;

[...]

Close to exponential loss when $x$ is large enough, i.e., there exist positive constants $c,a,\mu_{+},\mu_{-},x_{+}$, and $x_{-}$, such that,

$\displaystyle\forall x>x_{+}:-\ell^{\prime}(x)\leq c(1+e^{-\mu_{+}x})e^{-ax},$

(4)

$\displaystyle\forall x>x_{-}:-\ell^{\prime}(x)\geq c(1-e^{-\mu_{-}x})e^{-ax}.$

(5)

#### Assumption 3 (Smooth Loss) .

[...]

(D): (Without Stochasticity) The individual loss $\ell$ is locally smooth, i.e., for any $s_{0}\in\mathbb{R}$, there exists a positive real $H_{s_{0}}$, such that $\forall x,y\geq s_{0}$, $|\ell^{\prime}(x)-\ell^{\prime}(y)|\leq H_{s_{0}}|x-y|$.
```

> [!notation]
> - $\psi$ — the per-example margin loss as a function of the margin $z$; the source writes it $\ell$ and the argument $x$.
> - $z, z'$ — margins of a training example.
> - $s_0$ — the lower end of the interval on which the derivative is Lipschitz.
> - $c$, $a$, $\mu_+$, $\mu_-$, $z_+$, $z_-$ — the constants of the exponential tail.
> - $C_{s_0}$ — the local Lipschitz constant of $\psi'$ above $s_0$; the source writes it $H_{s_0}$.

## Remarks

- The logistic loss and the exponential loss both satisfy the exponential tail; the exponential loss is covered by the local smoothness condition but not by global smoothness ([[wang2022does]], Section 3).
- The stronger global smoothness of [[Smooth decreasing loss with an exponential tail]] implies this local condition.
