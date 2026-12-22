---
type: result
summary: "If training from a symmetric start ends where the loss curves up in all directions, all nearby starts end there and lose their asymmetry exponentially; if the loss curves down across the symmetric set there, almost all of them leave."
rigor: proved
kind: theorem
provenance: original
author: "Claude Opus 5.6"
date: "2026-12-22"
assumes: ["[[Loss invariant under a group of orthogonal maps of the parameters]]", "[[The Hessian of the training objective is locally Lipschitz]]", "[[Start near a parameter vector that the symmetry leaves fixed]]", "[[The gradient flow from the symmetric start converges]]", "[[Gradient flow (definition)]]"]
independent-of: [data, target, architecture]
proof-uses: ["[[Small weights line up with a symmetric set because they grow along it, and the curvature across it decides whether they come closer]]"]
about: ["[[Symmetries of the loss landscape]]", "[[Specialization of attention heads]]", "[[Training dynamics of attention]]"]
review: draft
---

Let the training objective be [[Loss invariant under a group of orthogonal maps of the parameters|invariant under a group of orthogonal maps]], with the symmetric set $\mathcal{I}$, and let [[The Hessian of the training objective is locally Lipschitz|its Hessian be locally Lipschitz]]. Let the [[Gradient flow (definition)|gradient flow]] from $\bar\theta_0\in\mathcal{I}$ [[The gradient flow from the symmetric start converges|converge to a point $\theta^\star$]]. This point lies in $\mathcal{I}$, and the Hessian $H_\star=\nabla_\theta^2\mathcal{L}(\theta^\star)$ maps $\mathcal{I}$ to itself and the directions across it to themselves. Let $h_\parallel$ be its smallest eigenvalue on $\mathcal{I}$ and $h_\perp$ its smallest eigenvalue across $\mathcal{I}$, and let $h_\parallel>0$. Consider the flows $\theta_t$ [[Start near a parameter vector that the symmetry leaves fixed|from $\bar\theta_0+\varepsilon\xi$ with $\lVert\xi\rVert\le1$]].

**(a) If $h_\perp>0$, the set attracts them.** For every positive $a<h_\perp$ there are $\varepsilon_0>0$ and $C$ such that for all $\varepsilon\le\varepsilon_0$, all $\xi$ and all $t\ge0$

$$\theta_t\to\theta^\star\ \text{ as }t\to\infty,\qquad\lVert\theta_t^\perp\rVert\le C\,\varepsilon\,\mathrm{e}^{-at}.\tag{1}$$

**(b) If $h_\perp<0$, almost all of them leave.** There are $\rho>0$ and $\varepsilon_0>0$ such that for every $\varepsilon\le\varepsilon_0$ and almost every $\xi$ in the unit ball the flow reaches the distance $\rho$ from $\mathcal{I}$ at some time. The distance $\rho$ does not depend on $\varepsilon$ and $\xi$.

> [!notation]
> - $H_\star$ — the Hessian of the training objective at the limit of the flow from the symmetric start.
> - $h_\parallel$, $h_\perp$ — the smallest eigenvalues of $H_\star$ on the symmetric set and across it.
> - $a$ — a rate of decay.
> - $C$, $\varepsilon_0$ — constants that do not depend on $\varepsilon$ and $\xi$.
> - $\rho$ — a distance from the symmetric set.

## Proof

The theorem on [[Small weights line up with a symmetric set because they grow along it, and the curvature across it decides whether they come closer|small starts for a fixed time]] is called Theorem 1 here. The limit of a gradient flow is a critical point, $\mathcal{I}$ is closed, and $\bar\theta_t\in\mathcal{I}$, so $\theta^\star\in\mathcal{I}$ and $\nabla\mathcal{L}(\theta^\star)=0$. The Hessian splits by step 1 of the proof of Theorem 1. Let $M$ be a bound on the rate at which the Hessian changes within the distance 1 of $\theta^\star$.

**Part (a).** Let $c=\frac12\min(h_\parallel,h_\perp)$. As the Hessian is continuous, there is an $r\in(0,1]$ such that on the ball $\mathcal{U}$ of radius $r$ around $\theta^\star$ all eigenvalues of the Hessian are at least $c$, and $\langle v,\nabla^2\mathcal{L}(\theta)v\rangle\ge a\lVert v\rVert^2$ for every $v$ across $\mathcal{I}$. Choose $T$ with $\lVert\bar\theta_T-\theta^\star\rVert\le r/3$. By Theorem 1 there are $\varepsilon_0$ and $\kappa$ such that for $\varepsilon\le\varepsilon_0$ the flow $\theta_t$ exists up to $T$, $\lVert\theta_T-\bar\theta_T\rVert\le r/3$, and $\lVert\theta_t^\perp\rVert\le \kappa\varepsilon$ for $t\le T$. So $\theta_T\in\mathcal{U}$. In $\mathcal{U}$

$$\frac{\mathrm{d}}{\mathrm{d}t}\lVert\theta_t-\theta^\star\rVert^2=-2\langle\theta_t-\theta^\star,\nabla\mathcal{L}(\theta_t)-\nabla\mathcal{L}(\theta^\star)\rangle\le-2c\lVert\theta_t-\theta^\star\rVert^2 .$$

So the flow stays in $\mathcal{U}$ and converges to $\theta^\star$. With $\theta_t$ also $\Pi\theta_t$ and the segment between them lie in $\mathcal{U}$, because $\theta^\star\in\mathcal{I}$. So the rate in formula (1) of Theorem 1 is at most $-a$ for $t\ge T$. This gives (1) with $C=\kappa\mathrm{e}^{aT}$.

**Part (b), step 1: a flow that leaves does so across $\mathcal{I}$.** For $\rho\le\frac12$ let

$$\mathcal{Z}=\bigl\{\theta:\ \lVert\Pi\theta-\theta^\star\rVert\le\tfrac\rho2,\ \lVert\theta^\perp\rVert\le\rho\bigr\}.$$

All its points are within the distance $2\rho$ of $\theta^\star$. Let $\rho$ be so small that the Hessian has eigenvalues of at least $h_\parallel/2$ on $\mathcal{I}$ at all points of $\mathcal{Z}\cap\mathcal{I}$, and that $M\rho<h_\parallel/2$. Write $\zeta=\Pi\theta-\theta^\star$ and consider $\psi(u)=\Pi\nabla\mathcal{L}(\Pi\theta+u\theta^\perp)$ for $0\le u\le1$. Its derivative at $u=0$ is $\Pi\nabla^2\mathcal{L}(\Pi\theta)\theta^\perp=0$, because the Hessian at a point of $\mathcal{I}$ maps $\theta^\perp$ to a vector across $\mathcal{I}$. At $u$ the derivative has a length of at most $Mu\lVert\theta^\perp\rVert^2$. So $\lVert\Pi\nabla\mathcal{L}(\theta)-\nabla\mathcal{L}(\Pi\theta)\rVert\le\frac M2\lVert\theta^\perp\rVert^2$, and for a flow in $\mathcal{Z}$

$$\frac{\mathrm{d}}{\mathrm{d}t}\frac{\lVert \zeta_t\rVert^2}2\le-\frac{h_\parallel}2\lVert \zeta_t\rVert^2+\frac M2\rho^2\lVert \zeta_t\rVert .$$

At $\lVert \zeta_t\rVert=\rho/2$ the right side is $\frac{\rho^2}{4}\bigl(M\rho-\frac{h_\parallel}{2}\bigr)<0$. So a flow that is in $\mathcal{Z}$ can leave it only through a point with $\lVert\theta^\perp\rVert=\rho$.

**Step 2: few flows stay in $\mathcal{Z}$.** Let $V_-$ be the span of the eigenvectors of $H_\star$ with negative eigenvalues, $V_+$ its orthogonal complement, and $-h<0$ the largest of the negative eigenvalues. $V_-$ is not trivial, because $h_\perp<0$. Let $\rho$ be also so small that $2M\rho\le h/8$, so that the Hessian differs from $H_\star$ by at most $h/8$ on $\mathcal{Z}$. Let $\theta_t\ne\theta'_t$ be two flows that stay in $\mathcal{Z}$ for all $t\ge T$. Their difference $\delta_t$ solves $\frac{\mathrm{d}}{\mathrm{d}t}\delta_t=-D_t\delta_t$ with a symmetric matrix $D_t$, the mean of the Hessian over the segment between them, which lies in $\mathcal{Z}$. So $\lVert D_t-H_\star\rVert\le h/8$. Let $\delta_t^-$ and $\delta_t^+$ be the parts of $\delta_t$ in $V_-$ and $V_+$, and $q_t=\lVert \delta_t^-\rVert^2-\lVert \delta_t^+\rVert^2$. Then

$$\tfrac12\frac{\mathrm{d}q_t}{\mathrm{d}t}=-\langle \delta_t^-,D_t\delta_t\rangle+\langle \delta_t^+,D_t\delta_t\rangle\ge h\lVert \delta_t^-\rVert^2-\tfrac h8\lVert \delta_t\rVert\bigl(\lVert \delta_t^-\rVert+\lVert \delta_t^+\rVert\bigr)\ge h\lVert \delta_t^-\rVert^2-\tfrac h4\lVert \delta_t\rVert^2 .$$

If $q_t\ge0$, then $\lVert \delta_t\rVert^2\le2\lVert \delta_t^-\rVert^2$, and the right side is at least $\frac h2\lVert \delta_t^-\rVert^2\ge\frac h2q_t$. It is positive, because $\delta_t\ne0$ by uniqueness. So if $q_T\ge0$, then $q_t$ increases and grows at least like $\mathrm{e}^{ht}$, which contradicts that the flows stay in the bounded set $\mathcal{Z}$. Hence $\lVert \delta_T^-\rVert<\lVert \delta_T^+\rVert$. Let $\mathcal{Q}$ be the set of the points $\theta_T$ from which the flow stays in $\mathcal{Z}$ for all $t\ge T$. We have shown that the points of $\mathcal{Q}$ are the graph of a function from a subset of $V_+$ to $V_-$ that is Lipschitz with the constant 1. As $V_-$ has a dimension of at least one, $\mathcal{Q}$ has measure zero in $\mathbb{R}^p$.

**Step 3: back to the start.** Fix $\rho$ as above and then $T$ with $\lVert\bar\theta_T-\theta^\star\rVert\le\rho/4$. By Theorem 1 there is an $\varepsilon_0$ such that for $\varepsilon\le\varepsilon_0$ all flows exist up to $T$ and $\lVert\theta_T-\bar\theta_T\rVert\le\rho/4$, so that $\theta_T\in\mathcal{Z}$. For a given $\varepsilon$ the map that takes the start to $\theta_T$ is one-to-one, and its inverse is the flow backwards in time, which is Lipschitz on compact sets. So the starts for which $\theta_T\in\mathcal{Q}$ have measure zero. For all others the flow leaves $\mathcal{Z}$ after $T$, and by step 1 it has the distance $\rho$ from $\mathcal{I}$ when it does so. $\square$

> [!notation]
> - $M$ — a bound on the rate at which the Hessian changes near $\theta^\star$.
> - $c$, $\kappa$, $r$ — positive constants.
> - $\mathcal{U}$ — a ball around $\theta^\star$.
> - $v$ — a direction across the symmetric set.
> - $\mathcal{Z}$ — a neighbourhood of $\theta^\star$ in the shape of a cylinder around the symmetric set.
> - $\zeta$ — the difference between the projection of the parameters onto the symmetric set and $\theta^\star$.
> - $\psi$ — the part along the symmetric set of the gradient on the segment from the projection of the parameters to the parameters.
> - $u$ — a number between 0 and 1.
> - $V_-$, $V_+$ — the span of the eigenvectors of $H_\star$ with negative eigenvalues, and its orthogonal complement.
> - $h$ — the smallest size of a negative eigenvalue of $H_\star$.
> - $\delta_t$ — the difference of two flows, with the parts $\delta_t^-$ and $\delta_t^+$ in $V_-$ and $V_+$.
> - $D_t$ — the mean of the Hessian over the segment between two flows.
> - $q_t$ — the squared length of $\delta_t^-$ minus that of $\delta_t^+$.
> - $\mathcal{Q}$ — the set of the points from which the flow never leaves $\mathcal{Z}$.
> - $T$ — a time after which the flow from the symmetric start is close to its limit.

## Remarks

- **Only the end of the path counts.** On the way the curvature across $\mathcal{I}$ may be negative. In case (a) the distance to $\mathcal{I}$ can first grow by a large factor and then decay. The factor decides how small $\varepsilon_0$ is.
- **Both cases occur.** For $\mathcal{L}(\theta)=\frac12(\theta_1-1)^2-\frac12\theta_1\theta_2^2+\frac14\theta_2^4$ and the reflection $\theta_2\mapsto-\theta_2$ the flow from zero stays on the axis $\theta_2=0$ and tends to $(1,0)$. The curvature across the axis is $-\theta_1$ on it, so it ends at $-1$, and every small start with $\theta_2\ne0$ leaves. With the sign of the second term reversed the axis attracts them.
- **What decides in practice.** A penalty $\frac\lambda2\lVert\theta\rVert^2$ adds $\lambda$ to $h_\perp$. If the loss itself is flat where training ends, the penalty alone makes the set attractive.
- **Limits.** The theorem says nothing if $h_\perp=0$, if the path has no limit, or if $h_\parallel\le0$, for example at a minimum in a flat valley inside $\mathcal{I}$. In case (b) it does not say where the flows go, nor that they stay away from $\mathcal{I}$. "Almost every" is with respect to volume, so it covers a random start with a density.
- **What is new.** That gradient methods avoid saddle points from almost every start is known ([[Gradient descent from almost every initialization avoids strict saddles without assuming isolated critical points]]), and part (b) has the same proof idea. For networks trained on augmented data [[Augmented and equivariant training share their equivariant stationary points but not the stable ones]] compares the stability of single points. Here the statement is about all small starts at once, with the distance to the symmetric set, and the exit is shown to be across this set.
- **Measured** in [[A small transformer lines up with the symmetry of its tokens by growing, and weight decay brings its weights onto the symmetric set]].
