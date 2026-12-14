---
type: result
rigor: proved
kind: theorem
assumes: ["[[Parity after a planar rotation with independent label noise]]", "[[Fixed finite width]]", "[[Two-layer network with an output scale]]", "[[Squared loss]]", "[[Initialization at a vanishing scale]]", "[[Gradient flow (definition)]]"]
quantity: ["[[Change in population loss from a neuron at fixed weights]]"]
uses: ["[[Change in population loss from a neuron at fixed weights]]", "[[The test effect of a cubic neuron on spherical parity data has a closed form]]", "[[Residual growth times on finite samples]]", "[[The first neuron to grow on a finite sample is selected by a cubic equation]]"]
architectures: ["[[Multilayer perceptron]]"]
summary: At a small first crossing, the winning growth direction determines the leading test gain even when the training gain is positive.
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Neuron alignment and condensation]]"]
review: draft
---

Fix a sample from [[Parity after a planar rotation with independent label noise|spherical parity]]. Train both layers of the finite bias-free sum $f(x)=\sum_j a_j(w_j^\top x)^3$ by gradient flow on half mean squared error, from fixed vectors scaled by $\varepsilon$. Assume the [[Residual growth times on finite samples|leading growth equations]] have a unique finite first winner. Suppose its unit direction tends at divergence to $U=(\zeta,v)$, a critical point of the restriction of $G_y$ to the unit sphere, with positive value and negative definite spherical Hessian. Write

$$c_U(x)=\zeta(v^\top x)^3,\qquad
D(U)=\left(\frac1n\sum_i c_U(x_i)^2\right)^{1/2}.$$

At the first individual prediction root mean square crossing of $\delta>0$, let $\chi$ be the neuron crossing and $g$ the sum of the others. Use the [[The test effect of a cubic neuron on spherical parity data has a closed form|population moments]] $A,M,C$. Then

$$\frac{\Delta(g,\chi)}{\delta}\longrightarrow\frac{A^\top M(c_U)}{D(U)},
\qquad
\frac{\hat\Delta_{\mathrm{train}}(g,\chi)}{\delta}
\longrightarrow\frac{G_y(U)}{D(U)}>0.$$

For random labels ($\beta=0$) the next order gives

$$\frac{\Delta(g,\chi)}{\delta^2}\longrightarrow
-\frac{C(c_U,c_U)}{2D(U)^2}<0.$$

Each arrow means the limit as $\delta\downarrow0$ of the upper limit as $\varepsilon\downarrow0$ of the absolute error is zero. A strictly positive or negative coefficient fixes the sign for sufficiently small thresholds and then sufficiently small starts. The first formula alone leaves a zero coefficient undecided.

> [!notation]
> - $a_j$, $\varepsilon$ — output weight of neuron $j$ and initialization scale.
> - $G_y$, $C$ — empirical growth potential and population inner product of two neurons.
> - $U$, $\zeta$, $v$ — limiting direction, its output coordinate and its input vector.
> - $c_U$, $D(U)$ — contribution of a unit direction and its training root mean square.
> - $\delta$, $\hat\Delta_{\mathrm{train}}$ — crossing threshold and gain evaluated on the training set.

## Proof

**Keeping the direction.** By [[The first neuron to grow on a finite sample is selected by a cubic equation|first growth on a fixed sample]], the first crossing belongs to the winner. For each sufficiently small fixed threshold its scaled time converges to the first divergence time, and the rescaled survivors stay bounded there. They also stay bounded up to the crossing. Indeed, at a fixed scaled time just before divergence they converge to the surviving leading trajectories. On a larger bounded ball their scaled velocities are bounded by the residual bound from decreasing loss and the cubic field. The remaining scaled duration can be made too short to leave that ball.

Take any sufficiently small closed spherical ball about $U$. On its boundary the tangential gradient of $G_y$ points strictly inward by the negative definite Hessian, using radial geodesics from $U$. Throughout the ball $G_y$ and $D$ have positive lower bounds, since $G_y$ is the empirical label correlation with the unit feature. Choose a fixed comparison time before divergence when the leading direction is interior. Compact convergence puts the actual direction inside too, with no earlier crossing for small enough $\varepsilon$ at fixed $\delta$.

Write the winning physical vector as $uV$ with norm $u$ and direction $V$. The training residual differs from the labels by $O(u^4+\varepsilon^4)$, so

$$\frac{\mathrm d}{\mathrm dt}(uV)=u^3\big(\nabla G_y(V)+O(u^4+\varepsilon^4)\big).$$

After tangential projection and division by $u$, the direction field is the spherical gradient with that small perturbation, multiplied by $u^2$. The norm cannot reach zero in finite time by uniqueness. Until crossing, $u^4 D(V)\le\delta$. Thus, while in the ball, the perturbation is uniformly small for small enough $\delta$ and then $\varepsilon$. It preserves the inward boundary inequality and prevents exit. This works for arbitrarily small balls.

**Reading the sign.** At the crossing $\chi/\delta=c_V/D(V)$ exactly. The other predictions are $O(\varepsilon^4)$ uniformly on the input sphere. The linear term in the [[Change in population loss from a neuron at fixed weights|gain]] divided by $\delta$ therefore tends to the claimed correlation, and the squared term divided by $\delta$ vanishes. On the sample the correlation is $G_y(V)/D(V)$. For random labels the population label term is identically zero. The background term divided by $\delta^2$ vanishes as $\varepsilon$ tends to zero at fixed $\delta$, leaving the negative half squared norm of the normalized feature. Continuity and the direction estimate give the limits. ∎

> [!notation]
> - $u$, $V$ — physical norm and direction of the growing neuron.

## Remarks

Both signs occur already with one training pair at angle zero and $0<\beta<1$. Take one neuron starting on the ray through $(1/2,\sqrt{3}\,y_1 x_1/2)$, where $x_1$ here is the entire sampled vector. This maximizes $G_y$ locally on the unit sphere. For fixed positive output coordinate the input direction has a strict quadratic maximum at $y_1 x_1$, and $\zeta(1-\zeta^2)^{3/2}$ has negative second derivative at $1/2$. The direction is stationary and the positive quartic potential gives finite radial divergence. The sign of $M_1(c_U)$ is the realized noise sign almost surely. A flipped training label gives a harmful neuron despite positive training gain.
