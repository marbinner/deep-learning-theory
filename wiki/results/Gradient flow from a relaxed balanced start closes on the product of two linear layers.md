---
type: result
summary: "If both factors of a two-layer linear network start at full rank and their hidden Gram matrices differ by a multiple of the identity, the end-to-end matrix follows an equation of its own for every loss."
rigor: proved
kind: theorem
provenance: published
source: "[[marcotte2026intrinsic]]"
locator: "Theorem 3.8; proof in Appendix H"
assumes: ["[[Deep linear network (definition)]]", "[[Two-layer linear network no wider than its input and its output]]", "[[Relaxed balanced initialization of a two-layer linear network]]", "[[Both factors of a two-layer linear network start at full rank]]", "[[Loss of a linear network that is a differentiable function of its end-to-end matrix]]", "[[Gradient flow (definition)]]"]
uses: ["[[Intrinsic dynamic property]]"]
shows: ["[[Intrinsic dynamic property]]"]
models: ["[[Deep linear network]]"]
independent-of: [data, target]
about: ["[[Closure of training on a small state]]"]
review: draft
---

Take a [[deep linear network (definition)|linear network]] with $L = 2$, width [[Two-layer linear network no wider than its input and its output|$m \le \min(c,d)$]] and a loss $\mathcal{L}(\theta) = \mathcal{J}(Z)$ of its [[Loss of a linear network that is a differentiable function of its end-to-end matrix|end-to-end matrix]] $Z = W^{(2)}W^{(1)}$, with $\mathcal{J}$ twice continuously differentiable. Let it start from [[Both factors of a two-layer linear network start at full rank|two factors of full rank]] $m$ that are [[Relaxed balanced initialization of a two-layer linear network|relaxed balanced]] with imbalance $\nu$. Then there is a neighbourhood of the start on which, as long as [[gradient flow (definition)|gradient flow]] stays in it,

$$\frac{\mathrm{d}Z}{\mathrm{d}t} = - \Pi \left[ \tfrac{\nu}{2} I_c + \tfrac12 \bigl( \nu^2 I_c + 4 Z Z^\top \bigr)^{1/2} \right] \nabla\mathcal{J}(Z) - \nabla\mathcal{J}(Z) \, \Pi' \left[ -\tfrac{\nu}{2} I_d + \tfrac12 \bigl( \nu^2 I_d + 4 Z^\top Z \bigr)^{1/2} \right] ,$$

where $\Pi$ and $\Pi'$ are the orthogonal projections onto the ranges of $Z$ and of $Z^\top$. The right-hand side depends on $Z$ and on the number $\nu$ alone, and $\nu$ does not change during training. So the start has the [[intrinsic dynamic property]] with respect to $Z$.

```quote
Consider $\theta_{0}\coloneqq(U_{t=0},V_{t=0})$ where both $U_{t=0}\in\mathbb{R}^{n\times r}$ and $V_{t=0}\in\mathbb{R}^{m\times r}$ have full rank $r\leq\text{min}(n,m)$, and assume $S=\lambda\mathrm{Id}_{r}$ for some $\lambda\in\mathbb{R}$. Then, on a neighborhood $\Omega$ of $\theta_{t=0}$: [...] where $\Pi_{A}$ is the orthogonal projector on $\mathrm{range}{A}$.
```

> [!notation]
> - $\Pi$ — the orthogonal projection onto the range of $Z$; $\Pi'$ is that onto the range of $Z^\top$.

## Proof

The source proves the theorem in its Appendix H. We give the reason for the formula. Under gradient flow $\dot Z = -W^{(2)}W^{(2)\top} \nabla\mathcal{J}(Z) - \nabla\mathcal{J}(Z) W^{(1)\top}W^{(1)}$, so it is enough to express the two Gram matrices $W^{(2)}W^{(2)\top}$ and $W^{(1)\top}W^{(1)}$ by $Z$. The imbalance is conserved, so $W^{(1)}W^{(1)\top} = W^{(2)\top}W^{(2)} - \nu I_m$ at every time, and

$$Z Z^\top = W^{(2)} W^{(1)} W^{(1)\top} W^{(2)\top} = \bigl( W^{(2)}W^{(2)\top} \bigr)^2 - \nu \, W^{(2)}W^{(2)\top} .$$

This is a quadratic equation for $W^{(2)}W^{(2)\top}$, whose non-negative solution on the range of $Z$ is the first bracket. The other factor gives the same equation with $-\nu$. Full rank is what makes the range of $W^{(2)}$ the range of $Z$.

## Remarks

- For $\nu = 0$ the formula was known (Eq. (13) of the source). For a width equal to $\min(c,d)$ the source credits it to earlier work of Dominé et al.
- The conclusion is local in time: it holds until the flow leaves the neighbourhood. For linear networks of any depth with square weight matrices the source proves the property on the whole parameter space, from a start at which every pair of neighbouring layers is relaxed balanced (Theorem 3.11).
- Without full rank, $Z$ and $\nu$ do not fix the velocity. With width one, two inputs and two outputs, one factor zero and the other a unit vector, two starts with the same $Z = 0$ and the same $\nu$ have different velocities of $Z$ for one loss ([[zhang2026global]], Appendix E, "Comparison with relaxed balance"). This rules out the formula, and any other function of $Z$ and $\nu$ alone. It does not decide whether each of the two starts has an equation of its own.
- The source applies the theorem to the pairs of an attention layer that enter the output through their product, the query and key projections and the value and output projections (its Example 2.4).
