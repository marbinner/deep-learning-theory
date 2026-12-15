---
type: result
summary: "Along the growing direction the leading error of a quadratic risk forecast has two cubic terms in a ratio determined by the growth factor."
kind: theorem
rigor: proved
assumes: ["[[Empirical gradient descent near a population saddle]]"]
independent-of: [architecture]
uses: ["[[Cubic correction to the quadratic population drop forecast]]"]
quantity: ["[[Time to a specified drop in population risk]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Predicting the learned function from early training]]", "[[Saddle-to-saddle dynamics]]"]
review: draft
---

Use [[Empirical gradient descent near a population saddle]] with the sample-dependent start, force and spectral hypotheses of [[Time to a risk drop from a perturbed saddle with a weaker growing direction]]. In particular the selected eigenvalue of the reference population Hessian $J$ is $-\mu<0$, with projection $Q$ and growth factor $\nu=1+\eta\mu$. The fastest growth factor $\rho$ satisfies $\rho<\nu^2$.

Use the [[Cubic correction to the quadratic population drop forecast|cubic corrections]] to the [[Quadratic forecast of a population risk drop|anchored score]]. For deterministic $r_n\to0$ with $nr_n\to\infty$, center time at the real $t_0$ solving $n^{-\gamma}\nu^{t_0}=\sqrt{r_n}$, where $n^{-\gamma}$ is the force scale. Uniformly over the integer steps in any fixed window around $t_0$,

$$\boxed{\ \Delta_t-\hat\Delta_t
=-\left(\frac16+\frac{1}{2\nu}\right)\hat T[z_t,z_t,z_t]
+o_{\mathbb P}(r_n^{3/2})\ }.$$

The term with coefficient $1/6$ is the cubic risk term along the affine path. The term with coefficient $1/(2\nu)$ arises from the change in the path. Both the full cubic correction and its positive continuation have error $o_{\mathbb P}(r_n^{3/2})$ in this window. The same error order holds at the random [[Time to a specified drop in population risk|first passage time]].

If $r_n^{3/2}/|\hat T[z_t,z_t,z_t]|$ is bounded in probability at the times considered, the sign of the actual drop minus the anchored score equals the **opposite** of the sign of the estimated third derivative along the displacement with probability tending to one. This concerns drop errors. Integer times can agree even when the drops differ.

> [!notation]
> - $\gamma$, $\mu$, $\nu$, $Q$ — exponent of the force scale, selected curvature magnitude, growth factor and projector.
> - $\rho$ — fastest growth factor per step of the linearized population update.
> - $\hat T$, $q_t$, $c_t$ — third derivative of the training loss at the actual start, unanchored quadratic drop and cubic term of the training loss along the forecast displacement.
> - $\hat\nu_t$, $h_t$ — estimated growth factor and full cubic correction.
> - $z_t$ — displacement in the affine recurrence.
> - $\bar\theta$, $\hat v$ — fixed reference start and negative empirical gradient at the modified start.
> - $\xi$ — actual start minus reference start.
> - $t_0$ — center of the crossing window in real time.

## Proof

Let $u_t=\theta_t-\theta_0$ be the actual displacement, $s_t=n^{-\gamma}\nu^t$, $M=I-\eta J$, $\hat M=I-\eta\hat J$ and $T=\nabla^3R(\bar\theta)$ at the reference. Write $T[v,v]$ for the vector whose inner product with $v'$ is $T[v',v,v]$.

**Change in the path.** The [[Predicting a population risk drop from the training gradient and Hessian|displacement estimates for the two paths]] give a high probability bound by a constant times $s_j$ for both displacements at all $j$ through the end of the window. For any fixed nonnegative integer $k$ and $t$ in the window,

$$u_{t-1-k}=\nu^{-1-k}z_t+o_{\mathbb P}(\sqrt{r_n}),\qquad
Qz_t=z_t+o_{\mathbb P}(\sqrt{r_n}).$$

Both follow from the common leading term $\nu^t Q\hat v/\mu$ at step $t$. The upper time is $O(\log n)$.

Set $e_t=u_t-z_t$. Taylor expansion of the sample gradient at the actual start gives

$$e_{j+1}=\hat M e_j-\frac{\eta}{2}T[u_j,u_j]+o_{\mathbb P}(s_j^2),\qquad e_0=0.$$

The remainder divided by $s_j^2$ tends to zero in probability uniformly through the window. Indeed all the points approach the reference uniformly, the finitely many individual third derivatives are continuous there and the atom frequencies converge. This also gives $\hat T-T=o_{\mathbb P}(1)$.

Since $\lVert\hat M-M\rVert=O_{\mathbb P}(n^{-1/2})$ and $\lVert M\rVert=\rho<\nu^2$, choose a fixed number $\omega$ strictly between $\rho$ and $\nu^2$. With probability tending to one $\lVert\hat M\rVert\le\omega$. On the preceding high probability events the terms of the iterated recurrence at lag $k$ are bounded by a constant times $s_t^2\nu^{-2}(\omega/\nu^2)^k$. First truncate the sum at a fixed lag. At each retained lag replace $\hat M^k$ by $M^k$ and $u_{t-1-k}$ by $\nu^{-1-k}z_t$ at cost $o_{\mathbb P}(r_n)$. The geometric bound then lets the truncation tend to infinity. Summing gives

$$e_t=-\frac{\eta}{2}(\nu^2 I-M)^{-1}T[z_t,z_t]+o_{\mathbb P}(r_n).$$

**Change in the score.** The reference is stationary. At the actual start the population gradient differs from $\hat J\xi$ by $O_{\mathbb P}(1/n)$, since the offset $\xi$ and $\hat J-J$ are both $O_{\mathbb P}(n^{-1/2})$. The population Hessian there differs from $\hat J$ by $O_{\mathbb P}(n^{-1/2})$. In the cubic expansion of the drop, subtract the anchored score and use $u_t=z_t+e_t$. This gives

$$\Delta_t-\hat\Delta_t=-z_t^\top J e_t-\tfrac16 T[z_t,z_t,z_t]+o_{\mathbb P}(r_n^{3/2}).$$

Indeed the discarded gradient, offset, Hessian and squared displacement error terms are bounded in probability on the scales $\sqrt{r_n}/n$, $r_n/\sqrt n$ and $r_n^2$. Each is negligible because $nr_n\to\infty$ and $r_n\to0$. The third-order Taylor remainder is negligible on the cubic scale by continuity.

In the cross term we can replace $z_t$ on the left by $Qz_t$ to this accuracy. On that space $J$ acts by $-\mu$ and the symmetric inverse above acts by $1/(\nu^2-\nu)$. Thus

$$-z_t^\top J e_t
=-\frac{\eta\mu}{2(\nu^2-\nu)}T[z_t,z_t,z_t]+o_{\mathbb P}(r_n^{3/2}).$$

Since $\eta\mu=\nu-1$ this is the second coefficient claimed. Replacing $T$ by $\hat T$ incurs only $o_{\mathbb P}(r_n^{3/2})$.

**Estimating the coefficient.** The projected force scaled by $n^\gamma$ has norm with a positive limiting distribution. Hence both $\lVert z_t\rVert/\sqrt{r_n}$ and its reciprocal are bounded in probability in the window. The estimated Rayleigh growth factor $\hat\nu_t$ converges to $\nu$ in probability and $q_t$ is positive with probability tending to one, with $r_n/q_t$ bounded in probability. The plug-in full correction therefore has the stated accuracy. On this event the positive continuation differs from it by

$$\sqrt{q_t^2+h_t^2}-q_t=\frac{h_t^2}{\sqrt{q_t^2+h_t^2}+q_t}=O_{\mathbb P}(r_n^2).$$

The sign assertion follows by dividing the error expansion by the magnitude of the third derivative on the event it is nonzero.

Finally, the actual and quadratic crossing times each differ from $t_0$ by a term bounded in probability. At either random time the same expansions hold, with any value assigned on the vanishing event of an infinite time. To see this, make the probability of leaving a fixed window arbitrarily small and use the uniform estimates inside it. ∎

> [!notation]
> - $u_t$, $s_t$, $e_t$ — actual displacement, displacement scale and actual minus forecast displacement.
> - $M$, $\hat M$, $T$ — population and empirical linearized update matrices and population third derivative at the reference.
> - $v$, $\omega$ — direction vector, also written with a prime for a second vector, and bound on the update norm.

## Remarks

A cubic polynomial can turn down. Along a ray with $q_t$ proportional to the squared radius and a negative $h_t$ proportional to its cube, the full cubic score without the offset eventually decreases. Its positive continuation grows without bound on that ray. This observation does not imply finite-sample crossing or monotonicity on a general trajectory.
