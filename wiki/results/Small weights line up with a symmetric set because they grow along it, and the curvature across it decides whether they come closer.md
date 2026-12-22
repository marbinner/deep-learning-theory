---
type: result
summary: "At a fixed time, small starts have an ever smaller share of their weights outside the set that a symmetry fixes, but their distance to it changes by a factor that the curvature across the set decides, and it can grow."
rigor: proved
kind: theorem
provenance: original
author: "Claude Opus 5.6"
date: "2026-12-22"
assumes: ["[[Loss invariant under a group of orthogonal maps of the parameters]]", "[[The Hessian of the training objective is locally Lipschitz]]", "[[Start near a parameter vector that the symmetry leaves fixed]]", "[[Gradient flow (definition)]]"]
independent-of: [data, target, architecture, regime]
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

- **Alignment is not attraction.** For small random weights $\bar\theta_0=0$. If the gradient at zero is not zero, the weights grow along $\mathcal{I}$ to a size that does not depend on $\varepsilon$, while the part across $\mathcal{I}$ stays of the order $\varepsilon$. So the cosine between the weights and their projection onto $\mathcal{I}$ tends to one even if the distance to $\mathcal{I}$ increases all the time. A measured alignment says that the start was small. It does not say that the set attracts.
- **At the start the set often repels.** If the output map of a network is zero, the loss does not depend on the other weights. So at zero weights the block of the Hessian that belongs to the other weights is zero. If the block that couples them to the output map is not zero across $\mathcal{I}$, the Hessian has a negative eigenvalue there.
- **An $\ell_2$ penalty** with the strength $\lambda$ adds $\lambda I$ to every Hessian. It lowers the right side of (1) by exactly $\lambda$ at the same weights. This is the only force towards $\mathcal{I}$ that does not depend on the loss.
- **Limits.** If zero is a critical point, as for networks with two or more trained factors in a row and no direct path, then $\bar\theta_t=0$ for all time, and the theorem says nothing about the share. Training then leaves zero after a time of the order $\log\frac1\varepsilon$, which is not a fixed time. The constants $C$ and $\varepsilon_0$ also depend on $T$, so the theorem does not say where training ends. That is the subject of [[The curvature across a symmetric set where training ends decides whether small starts end on it or leave it]].
- **Gradient descent.** With a fixed step size $\eta$ and a fixed number of steps, (2) holds with the product of the matrices $I-\eta\nabla_\theta^2\mathcal{L}(\bar\theta_t)$ over the steps in place of $\Phi_t$, by the same argument with sums in place of integrals. Formula (1) is for the flow only.
- **What is new.** The two facts behind it are standard in the theory of dynamical systems with a symmetry: the set of fixed points is invariant, and the linearized equation splits. For networks trained on augmented data, [[nordenfors2025optimization]] give the linear equation near the set (Proposition 3.13). The contribution here is the statement for small random weights and the separation of the share from the distance. It answers, for a fixed training time, a question left open in [[Exact gradient descent keeps a transformer in the invariant manifold of inductive reasoning]].
- **Measured** in [[A small transformer lines up with the symmetry of its tokens by growing, and weight decay brings its weights onto the symmetric set]].
