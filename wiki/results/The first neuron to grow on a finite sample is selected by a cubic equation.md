---
type: result
summary: A unique finite divergence predicts the first neuron to reach a small fixed prediction size on arbitrary fixed data, even without an assumption on its limiting direction.
rigor: proved
kind: theorem
assumes: ["[[A fixed finite sample of real vectors]]", "[[Real-valued labels]]", "[[Fixed finite width]]", "[[Initialization at a vanishing scale]]", "[[Two-layer network with an output scale]]", "[[Squared loss]]", "[[Gradient flow (definition)]]"]
quantity: ["[[Residual growth times on finite samples]]"]
uses: ["[[Residual growth times on finite samples]]"]
architectures: ["[[Multilayer perceptron]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Neuron alignment and condensation]]"]
review: draft
---

Use [[A fixed finite sample of real vectors|any fixed finite sample]] with [[Real-valued labels|scalar labels]], fixed width and no biases. Train both layers by [[Gradient flow (definition)|gradient flow]] from $\varepsilon\xi_j$ per neuron, with fixed $\xi_j$ and $\varepsilon\to0$. Take either $\varphi(z)=z^3$ or $\varphi(z)=z^2\tanh z$ and

$$f(x)=\sum_j a_j\varphi(w_j^\top x),\qquad
r_i=y_i-f(x_i),\qquad\mathcal L=\frac{1}{2n}\sum_i r_i^2.$$

Suppose the [[Residual growth times on finite samples|first growth time]] $T_1$ is finite with a unique winner. Measure each neuron by its own root mean square prediction

$$P_j=\left(\frac1n\sum_i (a_j\varphi(w_j^\top x_i))^2\right)^{1/2}.$$

For every sufficiently small fixed $\delta>0$ the first neuron reaching $P_j=\delta$ is that winner for all sufficiently small $\varepsilon$. At the first crossing $t_\delta$,

$$\varepsilon^2 t_\delta\to T_1.$$

All other neurons divided by $\varepsilon$ converge there to their surviving states at $T_1$. The parameter norm is bounded at the crossing and the loss is below the initial zero-predictor loss by a fixed positive amount depending on $\delta$. The result requires neither a limiting direction nor a separation condition on the inputs. If $T_1$ is infinite, the predictions remain $O(\varepsilon^4)$ on every fixed compact scaled time interval.

> [!notation]
> - $\varepsilon$, $\xi_j$ — initialization scale and fixed unscaled weights of neuron $j$.
> - $\tau$ — time scaled by $\varepsilon^2$.
> - $a_j$, $z$ — output weight and activation argument.
> - $r$ — vector of label residuals.
> - $q$, $G$ — rescaled neuron and its leading growth potential.
> - $P_j$, $\delta$ — individual prediction size and fixed positive threshold.

## Proof

**Until the first divergence.** Energy dissipation bounds travel on any finite physical time interval by Cauchy–Schwarz, so solutions exist there. On bounded rescaled balls, predictions are $O(\varepsilon^4)$ and the scaled field differs from the separate cubic equations with $r=y$ by $O(\varepsilon^2)$ by Taylor expansion. On any compact interval before divergence use a ball strictly containing the limiting trajectories. Grönwall's inequality up to its first exit proves uniform convergence and excludes the exit. This also proves the infinite-time case.

**Positive growth without choosing a direction.** Abbreviate $G_y$ by $G$. Along the winning leading trajectory write $q=NU$ for norm $N$ and unit direction $U$. By homogeneity,

$$\frac{\mathrm dN}{\mathrm d\tau}=4G(U)N^3,\qquad
\frac{\mathrm dG(U)}{\mathrm d\tau}=N^2\lVert\nabla_{\mathbb S} G(U)\rVert^2,$$

where the gradient in the second equation is tangent to the sphere. Finite divergence requires $G(U)>0$ somewhere. Thus for some $\kappa>0$ we have $G(U)>3\kappa$ throughout a final interval, and the norm tends to infinity.

Take a fixed comparison time $\tau_0<T_1$ late in this interval with large norm $N_0$. The other limiting trajectories stay bounded a little past $T_1$ in the unchanged field by uniqueness of the first divergence. Choose a common bound $Q$ for their rescaled norms with a spare margin. At $\tau_0$ in the full flow the winning neuron has physical norm at least $\varepsilon N_0/2$ and potential on its direction greater than $2\kappa$.

**Growth to a fixed size.** Write this physical neuron as $uU$, now using $U$ for its actual direction. Stop if $G(U)$ falls to $\kappa$, another neuron reaches $Q\varepsilon$, or $u$ reaches a small fixed $\rho$. Up to the stop the residual differs from $y$ by $O(u^4+\varepsilon^4)$. Thus

$$\frac{\mathrm d}{\mathrm dt}(uU)=u^3(\nabla G(U)+E),\qquad
\lVert E\rVert\le C(u^2+\varepsilon^4).$$

Here and below constants can depend on the fixed data and starts. Radial projection gives $\dot u\ge\kappa u^3$ for sufficiently small $\rho$ and $\varepsilon$. In particular $u$ stays above $\varepsilon N_0/2$. Tangential projection and completing the square give

$$\frac{\mathrm d}{\mathrm dt}G(U)\ge-\frac{u^2}{4}\lVert E\rVert^2\ge-C u^6.$$

The possible decrease is at most $C\rho^4/(4\kappa)$ by radial growth. Choose $\rho$ so this is less than $\kappa$. This estimate avoids accumulating a fixed angular error over a diverging angular clock.

The scaled duration is at most $2/(\kappa N_0^2)$. Other rescaled velocities are uniformly bounded while below $Q$ by bounded loss and Taylor expansion. Taking $\tau_0$ late enough prevents reaching $Q$, so the winner reaches $\rho$. This exit tends to $T_1$ in scaled time. A fixed earlier exit contradicts compact convergence, and the upper bound holds for arbitrarily late comparison times with $N_0\to\infty$.

**Reading out a neuron.** Let $F_i$ be the prediction of the growing neuron alone. Then

$$\frac1n\sum_i y_i F_i=u^4(G(U)+O(u^2)),\qquad P_j\le C u^4.$$

Cauchy–Schwarz bounds $P_j$ below by $c u^4$ with $c>0$ after reducing $\rho$ if necessary. At every fixed $\delta<c\rho^4$ a crossing occurs before exit. All others still have prediction size $O(\varepsilon^4)$. Compact convergence from below and the exit bound from above give the time limit. At the crossing $u$ is bounded below by $(\delta/C)^{1/4}$. The loss decrease since $\tau_0$ is at least the integral of $\dot u^2$, hence at least $\kappa(u^4-u_{\mathrm{start}}^4)/4$ with $u_{\mathrm{start}}=O(\varepsilon)$ at fixed $\tau_0$. This gives the fixed margin. Finally the surviving rescaled states converge at the crossing by the bounded rescaled velocities and convergence at every fixed earlier comparison time. ∎

> [!notation]
> - $N$, $U$ — norm and unit direction in the leading equation.
> - $\kappa$ — positive lower margin for the potential.
> - $\tau_0$, $Q$ — comparison time with norm $N_0$ and upper bound on surviving norms.
> - $u$, $\rho$ — physical norm of the winner and chosen exit norm.
> - $E$, $C$, $c$ — normalized field error and positive estimate constants.
> - $F_i$ — winning neuron's prediction at example $i$.

## Remarks

This predicts an individual contribution reaching a small threshold. It does not identify a loss plateau or a second neuron. The [[When an isolated fit determines the second neuron on a finite sample|second growth argument]] needs additional information about what the first neuron fits.
