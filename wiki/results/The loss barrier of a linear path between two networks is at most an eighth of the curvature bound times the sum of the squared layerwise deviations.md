---
type: result
summary: If the Hessian of a twice differentiable loss is bounded along the straight path between two parameter vectors, the loss barrier between them is at most an eighth of the bound times the sum of the squared deviations of the layers.
rigor: proved
kind: proposition
provenance: published
source: "[[lin2026spectral]]"
locator: "Proposition 6"
about: ["[[Linear mode connectivity]]"]
assumes: ["[[The training objective is twice continuously differentiable]]"]
independent-of: [data, target, architecture, initialization, algorithm, regime]
shows: ["[[Linear mode connectivity]]"]
quantity: ["[[Loss barrier along a linear path]]"]
uses: ["[[Error barrier]]"]
review: draft
---

Let $\mathcal{L}$ be the loss of a network of $L$ layers, twice differentiable along the straight path $\theta_t = (1-t)\, \theta_0 + t\, \theta_1$, $t \in [0,1]$, between the rebased parameters of one network and the parameters of the other — the endpoints the alignment of [[lin2026spectral]] produces, $\theta_0$ the transported parameters and $\theta_1$ the target — and suppose

$$\lVert \nabla_\theta^2 \mathcal{L}(\theta_t) \rVert \leq \beta \qquad \text{for all } t \in [0,1].$$

Then the [[Loss barrier along a linear path|loss barrier]] of the segment — the largest excess of the loss along it over the larger of the two endpoint losses, as the source measures it — satisfies

$$\mathrm{Bar}\bigl(\theta_0, \theta_1\bigr) = \max_{t \in [0,1]} \mathcal{L}(\theta_t) - \max\bigl\{\mathcal{L}(\theta_0),\, \mathcal{L}(\theta_1)\bigr\} \leq \frac{\beta}{8} \sum_{l=1}^{L} \alpha_l^2,$$

where $\alpha_l$ is the deviation of layer $l$ of one endpoint from layer $l$ of the other, the quantity the spectral objective of the source minimizes. The proof of the source bounds the barrier further by $\tfrac{\beta}{8} \lVert \theta_1 - \theta_0 \rVert^2$ along the way, and bounds $\lVert \theta_1 - \theta_0 \rVert^2$ by $\sum_{l=1}^{L} \alpha_l^2$ through the layerwise bound of its Proposition 5; the source states that distance form of the bound only with the directional curvature constant $\beta_{\mathrm{v}}$ of its equation (31) (Appendix E.4), not with $\beta$.

The proposition is the bridge from weight alignment to [[Linear mode connectivity]]: an alignment whose layerwise deviations $\alpha_l$ are small puts the two endpoints close, and the curvature bound along the segment converts that closeness into a small barrier.

```quote
## Proposition 6.

If $\mathcal{L}$ is twice differentiable with $\|\nabla^{2}\mathcal{L}(\bm{\theta}(t))\|_{2}\leq\beta$ for $t\in[0,1]$, then the loss barrier $\mathcal{B}(\bm{\theta}(t))$ is bounded by $\mathcal{B}(\bm{\theta}(t))\leq\frac{\beta}{8}\sum_{l=1}^{L}\alpha_{l}^{2}(\bm{T})$.
```

> [!notation]
> - $\beta$ — the bound on the operator norm of the Hessian of the loss along the interpolation segment, as the source writes it; the wiki's curvature bounds $U$ and $C$ are of [[Bounded curvature of the training objective]].
> - $\theta_0$, $\theta_1$ — the two parameter vectors at the ends of the segment; the source writes them `$\bm{\theta}^{A\to B}$` and `$\bm{\theta}^{B}$`, the rebased model and the target.
> - $\alpha_l$ — the deviation of layer $l$ of one endpoint from layer $l$ of the other; in [[lin2026spectral]] it is the projection error plus the alignment residual times the pseudoinverse norm of the map of the layer below, by its Proposition 5. The source writes it `$\alpha_l(\bm{T})$`, with `$\bm{T}$` the alignment maps; this note writes `$\alpha_l$`.
> - $\mathrm{F}$ — the subscript that marks the Frobenius norm of a matrix.
> - $\mathrm{Bar}$ — the loss barrier of the segment, measured above the larger endpoint loss as the source does; the wiki's [[Loss barrier along a linear path|loss barrier]] subtracts the linear interpolation of the endpoint losses instead.
> - $g$ — the loss restricted to the segment, $g(t) = \mathcal{L}(\theta_t)$, in the proof.
> - $v$ — the difference $\theta_1 - \theta_0$ of the two endpoint parameter vectors, in the proof.
> - $\beta_{\mathrm{v}}$ — the directional curvature constant of the source's equation (31), the sup over the segment of the directional curvature in the direction $v$ normalised by $\lVert v \rVert^2$; the source states the distance form of the barrier bound with it (Appendix E.4).
> - $s$ — the integration variable of the two integrals of the proof, running over $[0, t]$ and $[t, 1]$.

## Proof

The source proves it in Appendix E.3. Restrict the loss to the segment, $g(t) = \mathcal{L}(\theta_t)$ with $v = \theta_1 - \theta_0$; the chain rule gives $g''(t) = v^\top \nabla_\theta^2 \mathcal{L}(\theta_t)\, v$, so $|g''(t)| \leq \beta \lVert v \rVert^2$ on the segment. Two integrations by parts give the identity $g(t) = (1-t) g(0) + t g(1) - \int_0^t s(1-t) g''(s)\, \mathrm{d}s - \int_t^1 t(1-s) g''(s)\, \mathrm{d}s$; bounding $|g''|$ by $\beta \lVert v \rVert^2$ and evaluating the two integrals of the nonnegative kernels gives $g(t) \leq (1-t) g(0) + t g(1) + \tfrac{\beta}{2} t(1-t) \lVert v \rVert^2$, and $\max_t t(1-t) = 1/4$ turns this into the bound $\mathrm{Bar}(\theta_0, \theta_1) \leq \tfrac{\beta}{8} \lVert v \rVert^2$ on the barrier. Finally $\lVert v \rVert^2 = \sum_l \lVert W_1^{(l)} - W_0^{(l)} \rVert_{\mathrm{F}}^2 \leq \sum_l \alpha_l^2$ by the layerwise bound of Proposition 5, which gives the stated bound.

## Remarks

- The condition is on the curvature *along the segment only*: the source notes that if $\mathcal{L}$ is twice continuously differentiable in a neighbourhood of the path then the bound $\beta$ is finite and no global Hessian bound is needed, and that for ReLU and other nonsmooth activations the loss is generally only piecewise smooth, so a fully nonsmooth extension would need an additional pathwise weak-curvature assumption and is not claimed (Appendix E.4). The condition assumed here is [[The training objective is twice continuously differentiable]], which makes the segment bound available.
- The sharper condition is one-sided: the proof needs only a lower bound on the directional curvature $v^\top \nabla_\theta^2 \mathcal{L}(\theta_t)\, v \geq -\beta_- \lVert v \rVert^2$ along the segment, and the source notes that if the loss is convex along it one can take $\beta_- = 0$ and the bound correctly gives a zero barrier, while the two-sided norm bound implies it with $\beta_- \leq \beta$ (Appendix E.4). Only negative curvature can lift the interior of the segment above both endpoints. With the directional constant $\beta_{\mathrm{v}}$ of equation (31), the source states the distance form $\mathcal{B} \leq \tfrac{\beta_{\mathrm{v}}}{8} \lVert v \rVert^2$ (Appendix E.4); with $\beta$ it states the layerwise form above.
- The bound is quadratic in the endpoint distance and vanishes when the endpoints coincide; it is an upper bound, not an expansion: [[The loss barrier between two forked solutions is second order in their distance]] gives the second-order expansion of the same quantity for two minima, with an explicit cubic remainder, while this one holds for any two parameter vectors with a curvature bound along their segment.
- The barrier here is measured above the *larger* endpoint loss, as in the source's equation (14); the wiki's [[Loss barrier along a linear path|loss barrier]] subtracts the linear interpolation of the endpoint losses, and the two agree when the endpoint losses are equal.
- The proposition says nothing about which alignment achieves small $\alpha_l$: it converts the residual that the spectral objective of [[lin2026spectral]] minimizes into a barrier, and the experiments of that paper measure the barriers it reaches. The bound is stated for the full graph spectrum; the truncated-spectrum version the experiments use is in Appendix E.4 of the source.
- The source writes the barrier `$\mathcal{B}$` and the deviation `$\alpha_l(\bm{T})$`; the wiki's `$\mathcal{B}$` is the squared bias of a risk, so this note writes the barrier `$\mathrm{Bar}$` as the wiki's loss barrier does, and declares `$\alpha_l$` as the layerwise deviation here.