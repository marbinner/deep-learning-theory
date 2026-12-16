---
type: result
summary: For two points, a uniform data distribution and a nonconvex scalar loss on the interval [0,1], the worst-case minimizer has worst-case risk 0.6 but is not the minimizer of any weighted average, whose worst-case risk is 1.0.
rigor: proved
kind: proposition
provenance: published
source: "[[sagawa2020distributionally]]"
locator: "Section 4, Counterexample 1 and Figure 4"
assumes: ["[[Group DRO (definition)]]", "[[Uniform distribution on two points]]", "[[Scalar model class with a nonconvex loss]]"]
independent-of: [target, initialization, algorithm, regime]
about: ["[[Distributionally robust optimization]]"]
review: draft
---

Let $P$ be the uniform distribution on the two points $\mathcal{Z}=\{z_1,z_2\}$, let the model class be the interval $\mathcal{M}=[0,1]$, and let the losses $\ell(\theta;z_1)$ and $\ell(\theta;z_2)$ be the two nonconvex functions of $\theta$ drawn in Figure 4 of the source. The worst-case risk is $\mathcal{R}(\theta)=\max\{\ell(\theta;z_1),\ell(\theta;z_2)\}$. Its minimizer $\theta^\star$ has worst-case risk $0.6$.

For any nonnegative weights $\alpha_1,\alpha_2$ with $\alpha_1+\alpha_2=1$ and $\alpha_1\ge\alpha_2$, the minimizer of the weighted loss $\alpha_1\ell(\theta;z_1)+\alpha_2\ell(\theta;z_2)$ is $\theta_1$, whose worst-case risk is $1.0$; when $\alpha_2\ge\alpha_1$ the minimizer is $\theta_2$ symmetrically. Hence no weighted average of the two point losses has $\theta^\star$ as its minimizer.

```quote
#### Counterexample 1 .

Consider a uniform data distribution $P$ supported on two points $\mathcal{Z}=\{z_{1},z_{2}\}$,
and let $\ell(\theta;z)$ be as in Figure 4,
with $\Theta=[0,1]$.
The DRO solution $\theta^{*}$ achieves a worst-case loss of $\mathcal{R}(\theta^{*})=0.6$.
Now consider any weights $(w_{1},w_{2})\in\Delta_{2}$ and w.l.o.g. let $w_{1}\geq w_{2}$.
The minimizer of the weighted loss
$w_{1}\ell(\theta;z_{1})+w_{2}\ell(\theta;z_{2})$
is $\theta_{1}$, which only attains a worst-case loss of $\mathcal{R}(\theta^{*})=1.0$.
```

> [!notation]
> - $P$ — the uniform distribution on the two points of $\mathcal{Z}$.
> - $\mathcal{Z}$ — the two-point support $\{z_1,z_2\}$ of the data distribution.
> - $z$ — a point of the data space; $z_1$ and $z_2$ are the two support points.
> - $\theta_1,\theta_2$ — the minimizers of the two weighted losses in the two cases $\alpha_1\ge\alpha_2$ and $\alpha_2\ge\alpha_1$.
> - $\alpha$ — a nonnegative weight on a point loss; $\alpha_1$ and $\alpha_2$ are the weights on $z_1$ and $z_2$.
> - $\mathcal{M}$ — the set of allowed models (parameter vectors $\theta$).

## Proof

The source states Counterexample 1 in Section 4 and draws the two loss curves in Figure 4. The curves and the two worst-case values $0.6$ and $1.0$ are the data of the counterexample; the source does not give an algebraic formula for them in the text. The remark following the counterexample notes that a first-order stationary point of some weighted risk need not be a minimizer of that weighted risk.

## Remarks

- The source writes the parameter interval as `\Theta=[0,1]` and the weights as `w_1,w_2`; this note writes $\mathcal{M}=[0,1]$ and $\alpha_1,\alpha_2$, because $\Theta$ is the neural tangent kernel and $w$ is a weight vector of a unit or linear predictor throughout the wiki.
- The counterexample shows that the convexity condition of [[Convex group DRO is equivalent to importance weighting]] cannot be dropped for arbitrary loss functions. It also motivates why the paper examines overparameterized neural networks separately: their loss is nonconvex, so a good worst-case solution need not arise from a fixed reweighting of the training points.
- The conclusion is a negative result for one two-point instance. It does not say that importance weighting fails for every nonconvex model, only that the equivalence with DRO does not hold in general.
