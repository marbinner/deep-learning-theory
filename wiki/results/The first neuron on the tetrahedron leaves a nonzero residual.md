---
type: result
summary: After the first growth time the leading neuron approaches a loss of 49/122 while all other neurons are still small. Its predictions stay near this limit until another neuron grows.
rigor: proved
kind: lemma
assumes: ["[[Tetrahedral inputs with unit labels]]", "[[Fixed finite width]]", "[[Initialization at a vanishing scale]]", "[[Two-layer network with an output scale]]", "[[Squared loss]]", "[[Gradient flow (definition)]]"]
quantity: ["[[Growth time of a neuron on tetrahedral inputs]]"]
uses: ["[[Neuron contributions on the tetrahedron follow an inverse square law near the first growth time]]", "[[Residual growth time on tetrahedral inputs]]"]
architectures: ["[[Multilayer perceptron]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Neuron alignment and condensation]]"]
review: draft
---

On the [[Tetrahedral inputs with unit labels|tetrahedron with labels one]], train both layers of a bias-free network by [[Gradient flow (definition)|gradient flow]] on half the mean [[Squared loss|squared loss]],

$$f(x)=\sum_{j=1}^m a_j\varphi(w_j^\top x),\qquad \varphi(z)=z^2\tanh z,\qquad
\mathcal L=\frac18\sum_{i=1}^4(1-f(x_i))^2.$$

Keep $m\ge 2$ fixed. Start at $(a_j,w_j)=\varepsilon\xi_j$ with each $\xi_j$ fixed, all four entries nonzero and one strictly smallest in magnitude. Assume a unique first [[Growth time of a neuron on tetrahedral inputs|growth time]] $T_1$. Number the first neuron and its predicted vertex first, as in the [[Residual growth time on tetrahedral inputs|residual growth calculation]].

There are times $t_0$ with $\varepsilon^2t_0\to T_1$ as $\varepsilon\to 0$ at which

$$\big(a_1\varphi(w_1^\top x_i)\big)_{i=1}^4\to (54,-2,-2,-2)/61,\qquad
\mathcal L\to 49/122,\qquad (a_j,w_j)/\varepsilon\to\zeta_j\quad(j>1).$$

After $t_0$, while each other neuron has norm at most $\rho$, the first prediction vector stays close to this limit. The supremum of its distance over that interval goes to zero as $\varepsilon$ and $\rho$ go to zero. The same holds for the distance of the network residual from $r^\star$.

> [!notation]
> - $\varepsilon$ — the positive scale multiplying the starting parameters.
> - $\xi_j$ — fixed starting vector of neuron $j$ before scaling.
> - $\zeta_j$ — the rescaled state of a remaining neuron at the switch of residuals.
> - $r$ — label minus prediction on the four vertices, with $r^\star$ the fixed residual in step two.
> - $z$ — activation argument, in particular the first neuron’s projection on vertex one.
> - $a_j$ — output weight of neuron $j$, with $a$ used for the first neuron alone.
> - $t_0$ — a time on entering the first loss plateau.
> - $\rho$ — a small upper bound on physical neuron size.

## Proof

The flow exists for every finite time. Indeed $\dot{\mathcal L}=-\lVert\dot\theta\rVert^2$ bounds the integral of squared speed by the initial loss. Cauchy–Schwarz then bounds travel on every finite interval, and the field is smooth.

**Minimum in the first sign region.** Write $(a,w)$ for the first neuron. Reversing both signs preserves predictions and commutes with the flow. Use the orientation with $a>0$, $z=w^\top x_1>0$ and $h_i=-w^\top x_i>0$ for $i>1$. The $h_i$ sum to $z$. Put $\beta=a\varphi(z)$ and $D(z)=\varphi(z/3)/\varphi(z)$. For the loss $\mathcal L_1$ with this neuron alone, convexity gives

$$8\mathcal L_1\ge (1-\beta)^2+3(1+\beta D(z))^2
\ge (1-\beta)^2+3(1+\beta/27)^2.$$

Indeed on the positive axis $\varphi$ is increasing and strictly convex. Its second derivative is $2\tanh z(1-z^2/\cosh^2 z)+4z/\cosh^2 z>0$. Apply Jensen's inequality to $(1+a\varphi(h_i))^2$. The logarithmic slope

$$\nu(z)=z\varphi'(z)/\varphi(z)=2+2z/\sinh(2z)$$

decreases strictly, so $D$ increases strictly from $1/27$.

The final quadratic divided by eight has unique minimum $49/122$ at $\beta=54/61$. Approaching that value forces $\beta\to54/61$ and $z\to0$. On the compact simplex of ratios $h_i/z$, the ratios $\varphi(h_i)/\varphi(z)$ converge uniformly to $(h_i/z)^3$ in the sense that their differences vanish. Strict convexity of the limiting summands forces $h_i/z\to1/3$. This proves the prediction limit for any minimizing sequence and a strictly positive loss gap on the boundary of the sign region. On the faces $a=0$ or $z=0$ the loss is $1/2$, and a zero $h_i$ precludes the limiting ratios.

**An isolated symmetric neuron reaches the infimum in the limit.** The ray $w=zx_1$ is invariant for one neuron by symmetry. Start with $a,z>0$ and loss below $1/2$. Both coordinates stay positive. On this ray

$$4\dot a=\varphi(z)(1-\beta)-3\varphi(z/3)(1+\beta D(z)),\qquad
4\dot z=a\left[\varphi'(z)(1-\beta)-\varphi'(z/3)(1+\beta D(z))\right].$$

Consequently

$$\frac{\mathrm d}{\mathrm dt}\left(\int_0^z\frac{2s}{\nu(s)}\,\mathrm ds-a^2\right)
=\frac{3a}{2}\varphi(z/3)(1+\beta D(z))\left(1-\frac{\nu(z/3)}{\nu(z)}\right)<0.$$

The loss bound keeps $\beta$ bounded and bounded away from zero. The decreasing expression bounds $z$ above, since $z\to\infty$ would force $a\to0$. There is no critical point in the interior. Along a sequence of times tending to infinity the speed tends to zero by loss dissipation. There $z$ must tend to zero, since a subsequence bounded away from zero would give a finite interior critical point. Multiply the equation for $\dot z$ by $z$ and use $\nu(0+)=3$. Every limit of $\beta$ satisfies $1-\beta-(1+\beta/27)/9=0$, giving $\beta=54/61$. Loss monotonicity now gives convergence to the infimum along the whole trajectory.

**Entry from the small start.** At $\tau=\varepsilon^2t=T_1-\varepsilon$, the [[Neuron contributions on the tetrahedron follow an inverse square law near the first growth time|inverse square law proof]] gives four equal leading magnitudes of order $\sqrt{\varepsilon}$ in physical parameters, with the corrected signs. Thus after orientation $z$ is of order $\sqrt{\varepsilon}$, $a/z\to1/\sqrt{3}$ and $h_i/z\to1/3$. The other rescaled states tend to $\zeta_j$. Indeed they are bounded in that proof, the network predictions are uniformly $O(\varepsilon^2)$ up to this time and the field error for bounded units is $O(\varepsilon^2)$ on the scaled clock. Continuous dependence up to $T_1$ for their leading equations gives the assertion.

Follow the first neuron to a fixed small $z=\gamma$. For the continuation argument keep $1/6\le a^2/z^2\le1/2$, the ratios $h_i/z$ close to $1/3$ and the other rescaled norms below a fixed bound strictly above their limiting values. The other predictions are $O(\varepsilon^4)$. At equal ratios the leading values of $\dot a/z^3$ and $\dot z/(az^2)$ are $2/9$ and $2/3$ by the two ray equations. By Taylor expansion and continuity, for a sufficiently small neighbourhood and $\gamma$, $\dot z$ is bounded below by a positive constant times $z^3$ and

$$1/6<\frac{\mathrm d(a^2)}{\mathrm d(z^2)}<1/2.$$

Thus the weight ratio stays in range and the elapsed time is $O(1/\varepsilon)$. The other physical velocities are $O(\varepsilon^3)$, so their rescaled changes are $o(1)$.

To control the angles put $P_i=-h_i$ and $F(P)=(1-a\varphi(P))\varphi'(P)$. For distinct $i,k>1$, the tetrahedral inner products give

$$\dot P_i-\dot P_k=\frac a3\big(F(P_i)-F(P_k)\big)+O(\varepsilon^4az^2).$$

On negative arguments $F$ is decreasing since $\varphi''<0$ there. Hence each absolute difference is bounded by its initial $o(\sqrt{\varepsilon})$ plus $O(\varepsilon^4 z)$, integrating with $\dot z$ bounded below by a constant times $az^2$. The ratios therefore stay uniformly within $o(1)$ of $1/3$. This closes all three bounds through the exit.

At exit the first neuron approaches a compact segment of symmetric starts of loss below $1/2$, by the bounds on $a/\gamma$ and smallness of $\gamma$. The others vanish. For each fixed accuracy the isolated flow reaches it in a common finite time on that segment, by continuity, compactness and loss monotonicity. On this finite interval the actual flow converges uniformly to the corresponding isolated flows, stays in the sign region for the first neuron and changes each other rescaled state by $o(1)$. Choose accuracies tending to zero slowly enough that these errors and the extra scaled time tend to zero. Explicitly, for accuracy $1/k$ choose a common duration, then an initialization bound below which the errors and scaled duration are below $1/k$, taking successive bounds decreasing to zero. This gives $t_0$.

**Persistence.** While the remaining norms are at most $\rho$, their total predictions are $O(\rho^4)$ at fixed width. The full residual is bounded by the initial loss bound, so $|\mathcal L_1-\mathcal L|=O(\rho^4)$. Loss monotonicity keeps $\mathcal L_1$ below $49/122+o(1)+O(\rho^4)$ after $t_0$. The boundary gap keeps the first neuron inside the region. The minimizing sequence argument gives the uniform claim. ∎

> [!notation]
> - $h_i$ — magnitude of the first neuron's negative projection on vertex $i$.
> - $\beta$ — the prediction on the first vertex from that neuron.
> - $D$ — ratio of the activation at one third the projection to that at the projection.
> - $\nu$ — logarithmic slope of the activation.
> - $s$ — integration variable for the positive projection.
> - $\gamma$ — fixed positive projection at exit from the small region.
> - $P$ — a signed projection on another vertex.
> - $F$ — contribution of that projection to the input weight velocity before multiplication by the output weight.

## Remarks

The plateau is approached with $z\to0$ and $a\to\infty$. Treating it as a finite stationary network would miss the limiting residual.
