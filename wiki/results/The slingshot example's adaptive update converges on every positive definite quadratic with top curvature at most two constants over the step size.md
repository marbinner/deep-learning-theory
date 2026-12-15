---
type: result
aliases: ["The adaptive update of the slingshot example converges on every positive definite quadratic whose top curvature is at most two constants over the step size"]
summary: "On a strongly convex quadratic, the update that divides each gradient coordinate by its absolute value plus ξ converges from every start if the top Hessian eigenvalue is at most 2ξ/η, and the loss stays bounded at every curvature."
rigor: proved
kind: theorem
provenance: original
author: "Claude Opus 5.5 (claude-opus-5-5)"
date: "2026-12-13"
assumes: ["[[A strongly convex quadratic objective]]", "[[Each coordinate steps by its gradient over the gradient's absolute value plus a constant]]"]
independent-of: [data, target, architecture, initialization, regime]
supports: ["[[The adaptive denominator makes the last-layer norm growth stall at high curvature]]"]
about: ["[[Slingshot mechanism]]"]
review: draft
---

Let the training objective be the [[A strongly convex quadratic objective|strongly convex quadratic]] $\mathcal{L}(\theta) = \tfrac12 \theta^\top A \theta + v^\top \theta + c$ on $\mathbb{R}^p$, with $A$ symmetric and positive definite, and minimizer $\theta^\star = -A^{-1} v$. Train it with [[Each coordinate steps by its gradient over the gradient's absolute value plus a constant|the update that divides each coordinate of the gradient by its absolute value plus a constant]] $\xi > 0$, with step size $\eta > 0$. Write $e_t = \theta_t - \theta^\star$ for the error and $g_t = A e_t$ for the gradient at step $t$, so that the excess loss is $\mathcal{L}(\theta_t) - \mathcal{L}(\theta^\star) = \tfrac12 e_t^\top A e_t$. Then:

1. If $\lambda_{\max}(A) \le 2\xi/\eta$, the loss falls at every step by at least
   $$\mathcal{L}(\theta_t) - \mathcal{L}(\theta_{t+1}) \ge \eta \sum_{j=1}^{p} \frac{|g_{t,j}|^3}{(|g_{t,j}| + \xi)^2} ,$$
   which is positive unless $\theta_t = \theta^\star$, and $\theta_t \to \theta^\star$ from every start.
2. If $\lambda_{\max}(A) > 2\xi/\eta$, the minimizer is unstable. There is a radius $\rho > 0$ and a cone of directions around the eigenvectors of $A$ with eigenvalue above $2\xi/\eta$, such that every start $\theta_0 \ne \theta^\star$ in that cone with $\lVert \theta_0 - \theta^\star \rVert \le \rho$ leaves the ball of radius $\rho$ around $\theta^\star$ after finitely many steps.
3. At every curvature the loss stays bounded: with $\bar{g} = p\,(\xi + \eta \lambda_{\max}(A)/2)$,
   $$\mathcal{L}(\theta_t) - \mathcal{L}(\theta^\star) \le \max\Bigl( \mathcal{L}(\theta_0) - \mathcal{L}(\theta^\star),\ \frac{\bar{g}^2}{2 \lambda_{\min}(A)} + \eta \bar{g} \Bigr) \quad \text{for every } t .$$

[[Gradient descent (definition)|Gradient descent]] with the same step size diverges from almost every start once $\lambda_{\max}(A) > 2/\eta$. The threshold $2\xi/\eta$ on the top eigenvalue is the one that the source of the update gives as sufficient (Section 3.1 of [[thilak2022slingshot]]). The theorem shows that it is also where the minimizer stops being stable, for every positive definite Hessian and not only a diagonal one.

> [!notation]
> - $A$ — the Hessian of the quadratic objective, symmetric and positive definite.
> - $v$ — the vector of the linear term of the quadratic objective.
> - $c$ — the constant term of the quadratic objective.
> - $\theta^\star$ — the minimizer of the quadratic objective.
> - $e_t$ — the error $\theta_t - \theta^\star$ at step $t$.
> - $g_t$ — the gradient $A e_t$ of the quadratic objective at step $t$; $g_{t,j}$ is its coordinate $j$.
> - $\xi$ — the constant added to the absolute value of each coordinate of the gradient in the denominator of the update.
> - $\bar{g}$ — the level of the $\ell_1$ norm of the gradient above which a step lowers the loss, $p\,(\xi + \eta \lambda_{\max}(A)/2)$.
> - $z$ — a real number, in the proof of part 3.
> - $G$ — a bound on the norm of the gradient along the run, in the proof of part 1.
> - $r$ — the remainder $r(e)$ of the update at the minimizer: what it adds to $M e$.
> - $C$ — the cone of errors whose part on the unstable eigenvectors is at least as long as the rest.
> - $u$ — the length $\lVert P_{\mathrm{u}} e \rVert$ of the part of an error on the unstable eigenvectors.
> - $\rho$ — the radius of the ball around the minimizer that the starts in the cone leave.
> - $\Lambda$ — the diagonal matrix $\operatorname{diag}\bigl(1/(|g_{t,j}| + \xi)\bigr)$ by which the update scales the gradient.
> - $M$ — the matrix $I - (\eta/\xi) A$, the derivative of the update at the minimizer.
> - $P$ — an orthogonal projection: $P_{\mathrm{u}}$ projects on the eigenvectors of $A$ with eigenvalue above $2\xi/\eta$, the unstable ones, and $P_{\mathrm{s}}$ on the others.
> - $\nu_k$ — an eigenvalue of $A$, with $k$ running over the eigenvectors.
> - $\mu$ — the smallest modulus $|1 - \eta \nu_k/\xi|$ over the eigenvalues $\nu_k$ of $A$ above $2\xi/\eta$; it exceeds one.
> - $Q$ — the constant $\eta \lambda_{\max}(A)^2 / \xi^2$ that bounds the remainder of the update at the minimizer.

## Proof

Write $\Lambda = \operatorname{diag}\bigl(1/(|g_{t,j}| + \xi)\bigr)$. The update is $e_{t+1} = e_t - \eta \Lambda g_t$. Since the objective is quadratic, the excess loss changes in one step by

$$\mathcal{L}(\theta_{t+1}) - \mathcal{L}(\theta_t) = -\eta\, g_t^\top \Lambda g_t + \frac{\eta^2}{2} (\Lambda g_t)^\top A\, (\Lambda g_t) \le -\eta\, g_t^\top \Lambda g_t + \frac{\eta^2 \lambda_{\max}(A)}{2} \lVert \Lambda g_t \rVert^2 . \qquad (*)$$

*Part 1.* With $\eta \lambda_{\max}(A) / 2 \le \xi$, the right side of $(*)$ is at most

$$-\eta \sum_j \Bigl( \frac{g_{t,j}^2}{|g_{t,j}| + \xi} - \frac{\xi\, g_{t,j}^2}{(|g_{t,j}| + \xi)^2} \Bigr) = -\eta \sum_j \frac{|g_{t,j}|^3}{(|g_{t,j}| + \xi)^2} ,$$

which is the claimed decrease. It is positive unless $g_t = 0$, that is unless $\theta_t = \theta^\star$. The excess loss is therefore non-increasing and at least zero, so the decreases add up to at most $\mathcal{L}(\theta_0) - \mathcal{L}(\theta^\star)$. The gradient stays bounded, since $\lVert g_t \rVert^2 = e_t^\top A^2 e_t \le \lambda_{\max}(A)\, e_t^\top A e_t$, say by $G$. Each decrease is then at least $\eta \sum_j |g_{t,j}|^3 / (G + \xi)^2$, so $\sum_t \sum_j |g_{t,j}|^3$ is finite. Hence $g_t \to 0$, and $e_t = A^{-1} g_t \to 0$.

*Part 3.* For any real $z$, $z^2 \ge z^2 - \xi^2 = (|z| - \xi)(|z| + \xi)$, so each term of $g_t^\top \Lambda g_t$ is at least $|g_{t,j}| - \xi$, and $g_t^\top \Lambda g_t \ge \lVert g_t \rVert_1 - p \xi$. Each coordinate of $\Lambda g_t$ has modulus below one, so $\lVert \Lambda g_t \rVert^2 < p$. By $(*)$,

$$\mathcal{L}(\theta_{t+1}) - \mathcal{L}(\theta_t) < -\eta \bigl( \lVert g_t \rVert_1 - \bar{g} \bigr) .$$

If $\lVert g_t \rVert_1 \ge \bar{g}$, the loss falls. If $\lVert g_t \rVert_1 < \bar{g}$, it rises by less than $\eta \bar{g}$ from an excess loss of $\tfrac12 g_t^\top A^{-1} g_t \le \lVert g_t \rVert^2 / (2 \lambda_{\min}(A)) < \bar{g}^2 / (2\lambda_{\min}(A))$. In either case the excess loss after the step is at most the larger of its value before the step and $\bar{g}^2 / (2\lambda_{\min}(A)) + \eta \bar{g}$. By induction on $t$, it never exceeds the bound.

*Part 2.* Let $\lambda_{\max}(A) > 2\xi/\eta$ and $M = I - (\eta/\xi) A$. The update is $e_{t+1} = M e_t + r(e_t)$, where $r(e)$ has coordinates

$$r_j(e) = \eta\, g_j \Bigl( \frac{1}{\xi} - \frac{1}{|g_j| + \xi} \Bigr) = \frac{\eta\, g_j |g_j|}{\xi (|g_j| + \xi)} , \qquad g = A e ,$$

so that $|r_j(e)| \le \eta g_j^2 / \xi^2$ and $\lVert r(e) \rVert \le \eta \lVert g \rVert^2 / \xi^2 \le Q \lVert e \rVert^2$. The matrix $M$ is symmetric, with the eigenvectors of $A$, and the eigenvalue $1 - \eta \nu_k / \xi$ on an eigenvector of eigenvalue $\nu_k$. On the eigenvectors with $\nu_k > 2\xi/\eta$ these have modulus at least $\mu > 1$, the smallest of them. On the others, $0 < \nu_k \le 2\xi/\eta$, so they lie in $[-1, 1)$. Hence $\lVert P_{\mathrm{u}} M e \rVert \ge \mu \lVert P_{\mathrm{u}} e \rVert$ and $\lVert P_{\mathrm{s}} M e \rVert \le \lVert P_{\mathrm{s}} e \rVert$, because $M$ commutes with both projections.

Take the cone $C = \{e : \lVert P_{\mathrm{s}} e \rVert \le \lVert P_{\mathrm{u}} e \rVert\}$, and $e \in C$ with $u = \lVert P_{\mathrm{u}} e \rVert$. Then $\lVert e \rVert^2 \le 2u^2$, so $\lVert r(e) \rVert \le 2 Q u^2$. This gives

$$\lVert P_{\mathrm{u}} (Me + r(e)) \rVert \ge \mu u - 2 Q u^2 , \qquad \lVert P_{\mathrm{s}} (Me + r(e)) \rVert \le u + 2 Q u^2 .$$

Let $\rho = (\mu - 1)/(8Q)$. If also $u \le \rho$, then $2 Q u^2 \le (\mu - 1) u / 4$. The first bound is then at least $\bigl(1 + \tfrac34 (\mu - 1)\bigr) u$, and the second at most $\bigl(1 + \tfrac14(\mu - 1)\bigr) u$, which is smaller. So the next error lies in $C$ again, and its projection on the unstable eigenvectors has grown by the factor $1 + \tfrac34(\mu - 1) > 1$. Start from $e_0 \in C$, $e_0 \ne 0$, with $\lVert e_0 \rVert \le \rho$; then $P_{\mathrm{u}} e_0 \ne 0$. As long as $\lVert P_{\mathrm{u}} e_t \rVert \le \rho$, the errors stay in $C$ and $\lVert P_{\mathrm{u}} e_t \rVert$ grows geometrically. So after finitely many steps $\lVert e_t \rVert \ge \lVert P_{\mathrm{u}} e_t \rVert > \rho$.

*Gradient descent.* It gives $e_{t+1} = (I - \eta A) e_t$, whose component on a top eigenvector is multiplied by $|1 - \eta\lambda_{\max}(A)| > 1$ at every step when $\lambda_{\max}(A) > 2/\eta$. It diverges from every start with a nonzero component there. $\square$

## Remarks

- For a diagonal $A$, [[The slingshot example's adaptive update converges on a diagonal quadratic up to curvature two constants over the step size and stays bounded above it]] says more above the threshold. It shows a band around the minimizer, narrower than the step size, that every start enters, and an attracting orbit of period two. For a general $A$ the coordinates are coupled through the absolute values in the denominator, and this theorem bounds the loss rather than each coordinate. In simulations with random positive definite $A$ the largest coordinate of the error can exceed that of the start.
- The decrease of part 1 is the quantity a Lyapunov argument needs. The excess loss is a Lyapunov function of the update at or below the threshold, as it is for gradient descent with step size $\eta/\xi$ below $2/\lambda_{\max}(A)$, the step that the update takes where the gradient is small next to $\xi$.
- Part 2 says that the minimizer is unstable, not that almost every start fails to reach it. Neither does the theorem say where the run ends above the threshold, beyond the bound of part 3.
- For the conjecture this supports, the threshold is a property of the update alone: a curvature above $2\xi/\eta$ keeps the run from settling at the minimizer of a quadratic, whatever the Hessian's eigenvectors. In a quadratic, the run stays bounded instead. A smaller $\xi$ lowers the curvature that the update tolerates, as the source predicts.
