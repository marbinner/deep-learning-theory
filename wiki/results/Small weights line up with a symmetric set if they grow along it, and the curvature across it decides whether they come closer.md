---
type: result
summary: "If training from an exactly symmetric start leaves zero, small starts have an ever smaller share of their weights outside the symmetric set at a fixed time, but the curvature across the set decides whether they come closer to it."
rigor: proved
kind: theorem
provenance: original
author: "Claude Opus 5.6"
date: "2026-12-22"
assumes: ["[[Loss invariant under a group of orthogonal maps of the parameters]]", "[[The Hessian of the training objective is locally Lipschitz]]", "[[Start near a parameter vector that the symmetry leaves fixed]]", "[[Gradient flow (definition)]]"]
independent-of: [data, target, architecture]
about: ["[[Symmetries of the loss landscape]]", "[[Specialization of attention heads]]", "[[Training dynamics of attention]]"]
review: draft
---

Let the training objective be [[Loss invariant under a group of orthogonal maps of the parameters|invariant under a group of orthogonal maps]], with the symmetric set $\mathcal{I}$, and let [[The Hessian of the training objective is locally Lipschitz|its Hessian be locally Lipschitz]]. Let $\theta_t$ be any [[Gradient flow (definition)|gradient flow]].

**1. The exact rate.** If $\theta_0\in\mathcal{I}$, then $\theta_t\in\mathcal{I}$ for as long as the flow exists. If not, then $\theta_t\notin\mathcal{I}$ at every such time, and

$$\frac{\mathrm{d}}{\mathrm{d}t}\log\lVert\theta_t^\perp\rVert=-\frac{\langle\theta_t^\perp,A_t\theta_t^\perp\rangle}{\lVert\theta_t^\perp\rVert^2},\qquad A_t=\int_0^1\nabla_\theta^2\mathcal{L}\bigl(\Pi\theta_t+u\,\theta_t^\perp\bigr)\,\mathrm{d}u .\tag{1}$$

**2. Small starts.** Let the flow $\bar\theta_t$ [[Start near a parameter vector that the symmetry leaves fixed|from a point $\bar\theta_0\in\mathcal{I}$]] exist for $0\le t\le T$, and let $\Phi_t$ be the solution of the linear equation

$$\frac{\mathrm{d}\Phi_t}{\mathrm{d}t}=-\nabla_\theta^2\mathcal{L}(\bar\theta_t)\,\Phi_t,\qquad\Phi_0=I .$$

$\Phi_t$ maps $\mathcal{I}$ to itself and the directions across $\mathcal{I}$ to themselves. There are numbers $C$ and $\varepsilon_0>0$, which depend on $\mathcal{L}$, $\bar\theta_0$ and $T$ only, such that for $0<\varepsilon\le\varepsilon_0$ and $\lVert\xi\rVert\le1$ the flow from $\bar\theta_0+\varepsilon\xi$ exists up to $T$ and

$$\lVert\theta_t-\bar\theta_t-\varepsilon\,\Phi_t\xi\rVert\le C\varepsilon^2,\qquad \bigl\lvert\,\lVert\theta_t^\perp\rVert-\varepsilon\lVert\Phi_t\xi^\perp\rVert\,\bigr\rvert\le C\varepsilon^2\qquad(0\le t\le T).\tag{2}$$

**3. What follows for $\xi^\perp\ne0$ as $\varepsilon\to0$, at a fixed time $t\le T$.**

- **The share goes to zero.** If $\bar\theta_t\ne0$, then $\lVert\theta_t^\perp\rVert/\lVert\theta_t\rVert\to0$, whatever the curvature.
- **The distance need not.** The ratio $\lVert\theta_t^\perp\rVert/\lVert\theta_0^\perp\rVert$ tends to $\lVert\Phi_t\xi^\perp\rVert/\lVert\xi^\perp\rVert$. This limit is at most one if $\nabla_\theta^2\mathcal{L}(\bar\theta_s)$ has no negative eigenvalue across $\mathcal{I}$ for $s\le t$, and at least one if it has no positive one.

> [!notation]
> - $A_t$ — the Hessian of the training objective, averaged over the segment from the symmetric set to the current parameters.
> - $u$ — a number between 0 and 1.
> - $\bar\theta_t$ — the gradient flow from the point of the symmetric set near which training starts.
> - $T$ — a training time that does not depend on $\varepsilon$.
> - $\Phi_t$ — the linear map that takes a small perturbation at the start to the perturbation at time $t$, to first order.
> - $C$, $\varepsilon_0$ — constants that do not depend on $\varepsilon$ and $\xi$.
> - $s$ — a time up to $t$.

## Proof

**Step 1: gradient and Hessian on the symmetric set.** Differentiate $\mathcal{L}(g\theta)=\mathcal{L}(\theta)$. As $g$ is orthogonal, $\nabla\mathcal{L}(g\theta)=g\nabla\mathcal{L}(\theta)$ and $\nabla^2\mathcal{L}(g\theta)=g\,\nabla^2\mathcal{L}(\theta)\,g^{-1}$. For $\theta\in\mathcal{I}$ this gives $g\nabla\mathcal{L}(\theta)=\nabla\mathcal{L}(\theta)$ for every $g\in G$, so

$$\nabla\mathcal{L}(\theta)\in\mathcal{I}\qquad(\theta\in\mathcal{I}),\tag{3}$$

and it shows that the Hessian at $\theta$ commutes with every $g$. So it maps a vector that every $g$ leaves unchanged to such a vector, which means that it maps $\mathcal{I}$ to itself. As it is symmetric, it also maps the orthogonal complement of $\mathcal{I}$, the directions across the set, to itself.

**Step 2: part 1.** By (3) the gradient flow of $\mathcal{L}$ restricted to $\mathcal{I}$ solves the full equation. Solutions are unique, because the gradient is locally Lipschitz. So a flow that starts in $\mathcal{I}$ stays there, and by uniqueness backwards in time a flow that starts outside is never in $\mathcal{I}$. For the rate, $(I-\Pi)\nabla\mathcal{L}(\Pi\theta_t)=0$ by (3), so

$$\frac{\mathrm{d}\theta_t^\perp}{\mathrm{d}t}=-(I-\Pi)\bigl[\nabla\mathcal{L}(\theta_t)-\nabla\mathcal{L}(\Pi\theta_t)\bigr]=-(I-\Pi)A_t\theta_t^\perp .$$

The inner product with $\theta_t^\perp$, divided by $\lVert\theta_t^\perp\rVert^2$, is (1).

**Step 3: part 2.** By step 1 the equation for $\Phi_t$ keeps $\mathcal{I}$ and the directions across it apart, which is the first claim. Let $\Lambda\ge0$ be a bound on the norm of the Hessian, and $M$ a bound on the rate at which it changes, on the bounded set of points at a distance of at most 1 from the path $\bar\theta_t$, $0\le t\le T$. Let $z_t=\theta_t-\bar\theta_t$. As long as $\lVert z_t\rVert\le1$,

$$\frac{\mathrm{d}z_t}{\mathrm{d}t}=-\nabla^2\mathcal{L}(\bar\theta_t)z_t+r_t,\qquad\lVert r_t\rVert\le\tfrac{M}{2}\lVert z_t\rVert^2,\qquad\Bigl\lVert\frac{\mathrm{d}z_t}{\mathrm{d}t}\Bigr\rVert\le\Lambda\lVert z_t\rVert .$$

So $\lVert z_t\rVert\le\varepsilon\mathrm{e}^{\Lambda t}$, which is at most $\frac12$ up to $T$ if $\varepsilon\le\varepsilon_0=\frac12\mathrm{e}^{-\Lambda T}$. So $z_t$ does not reach the length 1 before $T$, and $\theta_t$ exists up to $T$. The difference $z_t-\varepsilon\Phi_t\xi$ is zero at the start and solves the same linear equation with the additional term $r_t$, whose length is at most $\frac M2\varepsilon^2\mathrm{e}^{2\Lambda T}$. By Grönwall's inequality its length is at most $C\varepsilon^2$ with $C=\frac M2T\mathrm{e}^{3\Lambda T}$. This is the first half of (2). The second half follows by applying $I-\Pi$, since $\bar\theta_t\in\mathcal{I}$ and $(I-\Pi)\Phi_t\xi=\Phi_t\xi^\perp$.

**Step 4: part 3.** $\Phi_t$ is invertible, so $\Phi_t\xi^\perp\ne0$. By (2), $\theta_t\to\bar\theta_t$ and $\lVert\theta_t^\perp\rVert=O(\varepsilon)$, which gives the first item if $\bar\theta_t\ne0$. As $\lVert\theta_0^\perp\rVert=\varepsilon\lVert\xi^\perp\rVert$, (2) also gives the limit in the second item. Let $v_s=\Phi_s\xi^\perp$, which is a direction across $\mathcal{I}$. Then $\frac{\mathrm{d}}{\mathrm{d}s}\lVert v_s\rVert^2=-2\langle v_s,\nabla^2\mathcal{L}(\bar\theta_s)v_s\rangle$, which has the sign claimed. $\square$

> [!notation]
> - $\Lambda$ — a bound on the norm of the Hessian near the path from the symmetric start.
> - $z_t$ — the difference between the two flows.
> - $r_t$ — the part of the change of $z_t$ that is not linear in it.
> - $v_s$ — the image of the part of $\xi$ across the symmetric set under $\Phi_s$.

## Remarks

- **Alignment is not attraction.** For small random weights $\bar\theta_0=0$. If the gradient at zero is not zero, the weights grow along $\mathcal{I}$ to a size that does not depend on $\varepsilon$, while the part across $\mathcal{I}$ stays of the order $\varepsilon$. So the cosine between the weights and their projection onto $\mathcal{I}$ tends to one even if the distance to $\mathcal{I}$ increases all the time. So a measured alignment does not show that the set attracts, because a small start alone produces it. To tell the two apart, measure the distance.
- **At the start the set often repels.** If the output map of a network is zero, the loss does not depend on the other weights. So at zero weights the block of the Hessian that belongs to the other weights is zero. If no element of $G$ mixes the output map with the other weights, the Hessian across $\mathcal{I}$ has the same block of zeros. If in addition the block that couples the two is not zero across $\mathcal{I}$, the Hessian has a negative eigenvalue there. A symmetry that exchanges layers is different: for $\frac12(1-\theta_1\theta_2)^2$ and the exchange of $\theta_1$ and $\theta_2$ the curvature across the set is $+1$ at zero.
- **An $\ell_2$ penalty** $\frac\lambda2\lVert\theta\rVert^2$ adds $\lambda I$ to every Hessian. It lowers the right side of (1) by exactly $\lambda$ at the same weights, whatever the loss is. It is a pull towards zero, and it shrinks the part in $\mathcal{I}$ as well. That weight decay shifts the curvature across the set in this way is known ([[ziyin2024symmetry]], Section 2.4).
- **Noise can also attract.** If the loss of every single example has the symmetry, as for an exchange of units or heads, the noise of minibatches can pull the weights to the set even where the loss curves down across it ([[chen2023stochastic]]). The theorem is about exact gradients and does not see this.
- **If zero is a critical point**, as for networks with two or more trained factors in a row and no direct path, then $\bar\theta_t=0$ for all time, and small weights do not line up with the set at a fixed time. By (2) the share outside it then tends to $\lVert\Phi_t\xi^\perp\rVert/\lVert\Phi_t\xi\rVert$, which is positive. Such a network leaves zero, if at all, after a time that grows without bound as $\varepsilon\to0$. For $\frac12(1-\theta_1\cdots\theta_p)^2$ and equal small factors this time is of the order $\log\frac1\varepsilon$ for $p=2$ and $\varepsilon^{2-p}$ for $p\ge3$.
- **Limits.** The constants $C$ and $\varepsilon_0$ also depend on $T$, so the theorem does not say where training ends. That is the subject of [[The curvature across a symmetric set where training ends decides whether small starts end there or leave]].
- **Gradient descent.** With a fixed step size $\eta$ and a fixed number of steps, (2) holds with the iterates from $\bar\theta_0$ in place of $\bar\theta_t$ and the product of the matrices $I-\eta\nabla_\theta^2\mathcal{L}$ at these iterates in place of $\Phi_t$, by the same argument with sums in place of integrals. The distance can then also grow because an eigenvalue across $\mathcal{I}$ is above $2/\eta$. Formula (1), and the claim that a start outside $\mathcal{I}$ never reaches it, are for the flow only.
- **What the proof uses of the symmetry.** Only (3): $\mathcal{I}$ is a linear subspace, and the gradient at its points lies in it. Differentiating (3) along $\mathcal{I}$ shows that the Hessian maps $\mathcal{I}$ to itself, and as it is symmetric it maps the orthogonal complement to itself. So the theorem holds for every linear subspace with this property.
- **What is new.** No step of the proof is. That the fixed points of a symmetry form an invariant set and that the linearized equation splits there are standard facts, and the first half of (2) is the usual linear equation for a small change of the start. For training they are known too. The gradient flow of an invariant function stays among the fixed points ([[arjevani2019principle]], Proposition 3), and for exchanges of hidden units a flow from outside does not reach the set in finite time ([[simsek2021geometry]], Lemma 2.1). For reflections [[ziyin2024symmetry]] shows that the Hessian splits (Theorem 1) and reads off from the linearized equation that the curvature across the set decides whether the part across it grows (Section 2.4). For augmented data [[nordenfors2025optimization]] and [[nordenfors2025data]] (proof of Theorem 3) derive the equation behind (1) up to a remainder of second order. [[zhao2026architecture]] argue without a bound that a start near a symmetric set drifts away from it slowly (Section 6.2). This note adds the consequence for small random weights, with an error bound and for every group of orthogonal maps: the share goes to zero whatever the curvature, and the distance need not. We did not find this stated in the sources named here.
- **An open question it answers in part.** [[Exact gradient descent keeps a transformer in the invariant manifold of inductive reasoning]] leaves open what happens near its set, which has the property (3). The answer here is for gradient flow, at a fixed training time, and if the gradient at zero weights is not zero.
- **Measured** in [[A small transformer lines up with the symmetry of its tokens by growing, and weight decay brings small starts onto the symmetric set]].
