---
type: result
summary: Two starts can agree on the first growth time, direction and survivor state while a small positive projection lets the first neuron fit both labels before the second grows.
rigor: proved
kind: proposition
assumes: ["[[Orthogonal unit training inputs]]", "[[Real-valued labels]]", "[[Fixed finite width]]", "[[Initialization at a vanishing scale]]", "[[Two-layer network with an output scale]]", "[[Squared loss]]", "[[Gradient flow (definition)]]"]
quantity: ["[[Residual growth times on finite samples]]"]
uses: ["[[Residual growth times on finite samples]]", "[[The first neuron to grow on a finite sample is selected by a cubic equation]]"]
architectures: ["[[Multilayer perceptron]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Neuron alignment and condensation]]"]
review: draft
---

Use two [[Orthogonal unit training inputs|orthogonal unit vectors]] in two dimensions as coordinate axes, both with label one. With no biases, train both layers of a width-two sum by [[Gradient flow (definition)|gradient flow]] on half mean squared error. Use either $\varphi(z)=z^3$ or $\varphi(z)=z^2\tanh z$. Write the two neurons in output-first order as $(a,u,v)$ and $(\beta,0,s)$. Compare the two initializations

$$(a,u,v)=\varepsilon c_\omega(1,1,\omega),\qquad
(\beta,0,s)=\varepsilon(1,0,\sqrt3)/\sqrt{6\sqrt3},\qquad
\omega\in\{0,1/2\}.$$

Choose $c_\omega$ as the square root of the [[Residual growth times on finite samples|leading divergence time]] of $(1,1,\omega)$ with residual $(1,1)$. In both cases the first leading divergence is at $\tau=\varepsilon^2 t=1$, the winning unit direction tends to $(1,\sqrt3,0)/2$, and the surviving leading neuron has the same state there.

- If $\omega=0$, the second neuron grows at scaled time tending to two, as measured by any sufficiently small fixed positive root mean square prediction threshold.
- If $\omega=1/2$, the second neuron stays $O(\varepsilon)$ in parameter norm for **all** time and the training loss tends to zero as $t\to\infty$ for each sufficiently small $\varepsilon$.

In the second case let $t_1,t_2$ be the first times the **network** predictions on the respective axes reach $1/2$. Define

$$J(z)=\int_0^z\frac{2\varphi(h)}{\varphi'(h)}\,\mathrm d h,\qquad
A=\sqrt{J(Z)},\qquad A\varphi(Z)=1,\quad Z>0.$$

Then $\varepsilon^2 t_1\to1$ and

$$\varepsilon(t_2-t_1)\ \longrightarrow
\frac{2(\omega^{-1}-1)}{3c_\omega A}.$$

Thus even exact knowledge of the first leading time, limiting direction and all surviving states is insufficient to decide whether another neuron grows. Fitting only on the limiting axis would leave residual $(0,1)$ and incorrectly predict another arrival in the second case.

> [!notation]
> - $\varepsilon$, $\tau$ — initialization scale and scaled time.
> - $a$, $u$, $v$ — output and two input weights of the first neuron.
> - $\beta$, $s$ — output and second input weight of the other neuron.
> - $\omega$, $c_\omega$ — relative second coordinate and scale matching the first times.
> - $z$, $h$, $J$ — activation argument, integration variable and balance integral.
> - $A$, $Z$ — limiting output and first input weight at a balanced fit of label one.

## Proof

**Matching the leading states.** In the leading equations with unit residual, temporarily use the physical weight letters for rescaled variables. The first neuron satisfies

$$2a'=u^3+v^3,\qquad 2u'=3a u^2,\qquad 2v'=3a v^2,$$

with derivatives in $\tau$. From positive $a,u$ the solution diverges in finite time by comparison of $u'$ with a positive constant times $u^2$. The smaller coordinate stays zero or stays bounded since $1/v-1/u$ is then a positive constant. Conservation of $3a^2-u^2-v^2$ gives the stated unit direction. Scaling all starting weights by $c_\omega$ divides the time by $c_\omega^2$. The second leading neuron has $s=\sqrt3\beta$ and $\beta'=3\sqrt3\beta^3/2$, giving divergence at two in both cases. Its trajectory up to time one is identical.

**Full-flow bounds.** Now use physical weights. The zero coordinate remains zero since $\varphi'(0)=0$. Write $r_1=1-a\varphi(u)$ and $r_2=1-a\varphi(v)-\beta\varphi(s)$. Then

$$2\dot a=r_1\varphi(u)+r_2\varphi(v),\qquad
2\dot u=a r_1\varphi'(u),\qquad 2\dot v=a r_2\varphi'(v),$$
$$2\dot\beta=r_2\varphi(s),\qquad 2\dot s=\beta r_2\varphi'(s).$$

For $z>0$, $2\le z\varphi'(z)/\varphi(z)\le3$, directly for the cubic and by $2+2z/\sinh(2z)$ otherwise. Hence $z^2/3\le J(z)\le z^2/2$ and the integrand extends by zero at zero. This also proves existence and uniqueness of $A,Z$. Differentiation shows that

$$a^2-J(u)-J(v),\qquad \beta^2-J(s)$$

are constant and $O(\varepsilon^2)$. The first is positive at initialization by the upper bound on $J$. All input coordinates stay nonnegative by uniqueness. The first output stays positive. Until the second neuron leaves a fixed small ball, bounded loss gives bounded $a\varphi(u),a\varphi(v)$, so the first integral bounds $a,u,v$ uniformly. At $u=v$ the difference $\dot u-\dot v$ is nonnegative while $\beta\ge0$.

If $\omega=0$ the two neurons evolve independently on their respective axes. Apply the [[The first neuron to grow on a finite sample is selected by a cubic equation|first growth theorem]] separately to each one-neuron problem with the two training examples. The unused coordinate stays zero even with its label present. This proves the first case.

**An initially small coordinate survives.** Take $\omega=1/2$. Fix a sufficiently small positive first prediction threshold as in the first theorem. At the crossing the second neuron has norm $O(\varepsilon)$ and it stays this small up to that time by the proof there. Up to a small fixed level $u=\rho$, both residuals are positive, $u\ge v$ and $\beta>0$. Indeed these hold initially and while $u\ge v$ the balance identities give $a=O(u+\varepsilon)$, so both residuals exceed $1/2$ for small enough $\rho$. The velocity comparison at equality preserves the order and $\dot\beta\ge0$. Choose $\rho$ small enough that this level must be reached before the prediction threshold. Its first time $t_0$ satisfies $\varepsilon^2t_0\to1$ by compact convergence before time one and the crossing upper bound.

Put $\Psi(z)=\int_z^1 \mathrm d h/\varphi'(h)$ for $z>0$. Then $\Psi(z)\sim1/(3z)$ at zero and

$$\frac{\mathrm d}{\mathrm dt}\big(\Psi(v)-\Psi(u)\big)=a(r_1-r_2)/2.$$

Up to $t_0$, $|r_1-r_2|\le C u^4$ since $u$ increases from $c_\omega\varepsilon$, and $\dot u\ge \kappa a u^2$ for positive constants $\kappa,C$. Hence the total change in this difference is bounded by $C\int_0^\rho u^2\,\mathrm du$ after adjusting constants. It follows that

$$\varepsilon \Psi(v(t_0))\to(\omega^{-1}-1)/(3c_\omega).$$

In particular $v(t_0)$ is of order $\varepsilon$, even though its fraction of the winning direction has vanished.

**The intermediate time interval.** Continue up to the first $t_3$ with $v=\rho$, stopping also if the second neuron doubles its norm at $t_0$. The uniform bounds imply that $u$ cannot fall below $\rho$ since $r_1>1/2$ on that boundary for small $\rho$. Thus $a$ is bounded below by a positive constant. Also $r_2\ge1/2$ while $v\le\rho$. Therefore $\dot v\ge \kappa v^2$ and this interval lasts $O(1/\varepsilon)$. The second neuron has speed at most a constant times its cubed norm by bounded loss. It cannot double in that time. The duration is also bounded below by a positive multiple of $1/\varepsilon$ since $\dot v\le C v^2$ there.

Over this interval $\int v^3\,\mathrm dt$ is bounded by changing variables using $\dot v\ge \kappa v^2$. Furthermore

$$2\dot r_1=-\big(\varphi(u)^2+a^2\varphi'(u)^2\big)r_1-\varphi(u)\varphi(v)r_2.$$

The damping coefficient is bounded below and the forcing has bounded absolute integral. Hence $\int |r_1|\,\mathrm dt=O(1)$. Consequently the time averages of $|r_1|$, $v^3$ and $|1-r_2|$ tend to zero. By compactness and the balance identity the time average of $|a-A|$ does too. Indeed outside a fraction of time tending to zero the pair $(u,a)$ must approach the unique positive solution of $a^2=J(u)$ and $a\varphi(u)=1$.

Integrating $-2\frac{\mathrm d}{\mathrm dt}\Psi(v)=a r_2$ from $t_0$ to $t_3$ gives the displayed delay limit with $t_3-t_0$ in place of $t_2-t_1$.

**Completion of the fit.** After $t_3$ both $u,v$ stay at least $\rho$ while the second neuron stays in the fixed small ball, again by the residual signs on the boundaries. Hence the two squared input velocities bound the loss from below up to a positive factor. Dissipation gives exponential loss decay, so the integral of the residual norm from $t_3$ onwards is uniformly bounded up to a possible stop. The speed of the second neuron is bounded by its cubed norm times a constant times that residual norm. Integrating the reciprocal squared norm bound shows it remains $O(\varepsilon)$ forever. This closes the continuation argument and proves convergence of the loss to zero.

The first half-label crossing occurs within bounded physical time after $t_0$ since $\dot u$ is bounded below by a positive constant until that crossing and $u$ is bounded. The second occurs within bounded time after $t_3$ by exponential decay and cannot occur earlier since $v\le\rho$ beforehand. These bounded offsets leave the delay limit unchanged. ∎

> [!notation]
> - $r$ — vector of actual label residuals.
> - $\rho$, $t_0$, $t_3$ — small fixed input weight level and times when the two coordinates reach it.
> - $\Psi$ — antiderivative used to measure growth from a small positive projection.
> - $\kappa$, $C$ — positive lower and upper bound constants that may change between estimates.

## Remarks

The mechanism separates two clocks. Once the output weight is large, a positive input coordinate of order $\varepsilon$ grows at a rate proportional to its square. A wholly small neuron still grows at a rate of order its cubed norm. The intermediate interval is invisible on the squared-scale clock. The same argument works with any fixed positive first scale $c_\omega$ if the second leading neuron still diverges strictly later, with first scaled time equal to the leading divergence for that scale.
