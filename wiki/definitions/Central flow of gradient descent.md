---
type: definition
kind: procedure
summary: The projected gradient flow of the training loss constrained to the set of parameters where the sharpness is at most two over the step size.
axis: algorithm
source: "[[cohen2025understanding]]"
locator: "Appendix A.2.3, Definition 5"
assumes: ["[[Three-times differentiable training objective]]"]
uses: ["[[Gradient descent (definition)]]", "[[Sharpness (definition)]]"]
review: draft
---

Let $\mathcal{L}$ be a [[Three-times differentiable training objective|three-times differentiable training objective]] on parameters $\theta$ and let $\eta>0$ be the step size of [[Gradient descent (definition)|gradient descent]]. Let $\lambda_{\max}(H(\theta))$ be the [[Sharpness (definition)|sharpness]], where $H(\theta)=\nabla_\theta^2\mathcal{L}(\theta)$ is the Hessian of $\mathcal{L}$, and let

$$\mathcal{S}_\eta=\{\theta:\lambda_{\max}(H(\theta))\le 2/\eta\}$$

be the stable set. The **gradient descent central flow** is the trajectory $\theta_t$ that satisfies

$$\frac{\mathrm{d}\theta_t}{\mathrm{d}t}=\mathrm{proj}_{T_{\mathcal{S}_\eta}(\theta_t)}\bigl[-\eta\nabla_\theta\mathcal{L}(\theta_t)\bigr]$$

for almost all $t\ge 0$, where $T_{\mathcal{S}_\eta}(\theta)$ is the tangent cone of $\mathcal{S}_\eta$ at $\theta$ and $\mathrm{proj}$ is the Euclidean projection onto a set.

> [!notation]
> - $\mathcal{S}_\eta$ — the stable set: the parameters at which the sharpness is at most $2/\eta$.
> - $T_{\mathcal{S}_\eta}(\theta)$ — the tangent cone of the stable set $\mathcal{S}_\eta$ at $\theta$.
> - $\mathrm{proj}$ — the orthogonal projection onto a set.

```quote
We say that $\{w(t)\}_{t\geq 0}$ follows the gradient descent central flow if for almost all $t$,
$$\displaystyle\frac{dw}{dt}=\mathrm{proj}_{T_{\mathbb{S}_{\eta}}(w)}[-\eta\nabla L(w)]\quad\mbox{where}\quad\mathbb{S}_{\eta}:=\{w~:~S(w)\leq 2/\eta\}.$$
(92)
The equivalence between the projection formulation (Definition 5) and the ODE formulation (Definition 4) follows from applying Lemma 2 to the vector $v=-\eta\nabla L(w)$ and noting $\sdcp(\alpha,\beta)=\sdcp(c\alpha,c\beta)$ for $c>0$.
```

## Remarks

- The source derives the flow heuristically by time-averaging the updates of gradient descent and then proves that the projection formulation is equivalent to an ordinary differential equation involving a semidefinite complementarity problem for the covariance of the oscillations (Appendix A.2.1 and A.2.2, Definition 4). That derivation is not a theorem that gradient descent follows the central flow.
- In the interior of the stable set the tangent cone is the whole space, so the flow is gradient flow. On the boundary with one active eigenvalue the tangent cone is the half-space of directions whose inner product with $\nabla_\theta\lambda_{\max}(H(\theta))$ is non-positive (Appendix A.2.3).
- The source states the flow for a loss $L$ on weights $w$; the wiki writes $\mathcal{L}$ and $\theta$.
