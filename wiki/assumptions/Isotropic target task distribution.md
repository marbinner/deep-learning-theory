---
type: assumption
summary: The target task vector is drawn from a distribution that is not aligned with any direction of the representation space more than average.
axis: target
source: "[[du2021fewshot]]"
locator: "Assumption 4.4"
review: draft
---

The true task vector of the target task is drawn from a distribution $\mu$ with

$$\left\lVert \mathbb{E}_{w \sim \mu}\!\left[ w w^\top \right] \right\rVert \leq O\!\left(\frac{1}{m}\right),$$

so that its second moment is no larger than that of the uniform distribution on the sphere of radius one in $m$ dimensions, up to a constant.

```quote
Assume that ${\bm{w}}_{T+1}^{*}$ follows a distribution $\nu$ such that $\left\|\operatorname{\mathbb{E}}_{{\bm{w}}\sim\nu}[{\bm{w}}{\bm{w}}^{\top}]\right\|\leq O\left(\frac{1}{k}\right).$ [...] the assumption $\left\|\operatorname{\mathbb{E}}_{{\bm{w}}\sim\nu}[{\bm{w}}{\bm{w}}^{\top}]\right\|\leq O(\frac{1}{k})$ means that the distribution of ${\bm{w}}_{T+1}^{*}$ does not align with any direction significantly more than average.
```

> [!notation]
> - $\mu$ — the distribution of the true task vector of the target task.

## Remarks

- The source writes the target task as `T+1`, its task vector as `w^*_{T+1}`, its distribution as `\nu` and the number of features as `k`. This note writes the target task as task $0$, as [[Two-stage transfer learning (definition)]] does, and the number of features as $m$.
- The condition lets a result state its bound for an average over target tasks rather than for a worst-case target. The source shows that it can be dropped at the cost of a factor $m$ in the first two terms of the bound (Remark 4.2).
