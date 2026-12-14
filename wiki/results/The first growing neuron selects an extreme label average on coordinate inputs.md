---
type: result
rigor: proved
kind: theorem
assumes: ["[[Repeated observations of coordinate inputs]]", "[[Balanced pairs of neurons on coordinate axes]]", "[[Binary labels in plus or minus one]]", "[[Squared loss]]", "[[Gradient flow (definition)]]", "[[Fixed finite width]]"]
quantity: ["[[Change in population loss from a neuron at fixed weights]]"]
uses: ["[[Change in population loss from a neuron at fixed weights]]"]
architectures: ["[[Multilayer perceptron]]"]
summary: For paired ReLU or cubic neurons, the first crossing on a balanced coordinate design selects the largest absolute label average and can increase test loss even as training loss falls.
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Neuron alignment and condensation]]"]
review: draft
---

Use [[Balanced pairs of neurons on coordinate axes|paired starts]] and [[Repeated observations of coordinate inputs|coordinate inputs]]. Conditional on the design, training labels are independent signs of mean $\beta_j$ at $e_j$, as for a fresh test label there. Train both layers by gradient flow on half mean squared error. For ReLU take the coordinate-preserving flow with derivative zero at each inactive coordinate.

A crossing occurs when the absolute contribution of one neuron at its own coordinate first reaches $c>0$. Break ties by coordinate order. This is a population root mean square threshold $c/\sqrt d$, also the training threshold on a balanced design. Put

$$A=q^{q/2},\qquad U=(c/A)^{1/(q+1)},\qquad
V=\begin{cases}\varepsilon^2/U&q=1,\\
(2\varepsilon^{-2}-U^{-2})^{-1/2}&q=3,\end{cases}
\qquad D=A V^{q+1}.$$

Assume $A\varepsilon^{q+1}<c/2$. Write $e_j$ for the standard coordinate vector. For a visited coordinate write $\hat\beta_j$ for its empirical mean label. That pair crosses in finite time exactly when $|\hat\beta_j|>c-D$. The crossing sign $s$ is the sign of $\hat\beta_j$.

**Which feature helps?** At the first crossing, with winning coordinate $J$, the training and [[Change in population loss from a neuron at fixed weights|population gains]] of the crossing neuron are

$$\hat\Delta=\frac{N_J c}{n}\left(|\hat\beta_J|+D-c/2\right)>0,\qquad
\Delta=\frac{c}{d}\left(s\beta_J+D-c/2\right).$$

**How much selection matters.** With $k$ visits per coordinate the winner maximizes $|\hat\beta_j|$. Write $M$ for that maximum. At a crossing $\hat\Delta-\Delta=c(M-s\beta_J)/d$. For any $0<\alpha<1$, the probability that a crossing occurs and this gap in absolute value exceeds

$$\frac{c}{d}\sqrt{\frac{2\log(2d/\alpha)}{k}}$$

is at most $\alpha$. Under independent fair labels every crossing is harmful, and the exact probability of such a crossing is

$$1-\left(2^{-k}\sum_{i=0}^k \binom{k}{i}
\mathbf 1\{|2i/k-1|\le c-D\}\right)^d.$$

> [!notation]
> - $\beta_j$, $\hat\beta_j$ — conditional label mean and empirical mean on coordinate $j$.
> - $A$, $c$, $U$, $V$, $D$ — output factor, threshold, winning and opposing output weight magnitudes at crossing and opposing contribution magnitude.
> - $J$, $M$, $\hat\Delta$ — winning coordinate, largest absolute label average and training gain.
> - $\alpha$ — tail probability.

## Proof

In the sum, $\mathbf 1$ denotes the indicator of the displayed inequality.

**Two scalar equations.** All other coordinates give zero activation and zero chosen derivative. The pair stays on its axis. For the cubic this follows by uniqueness of the smooth field. For ReLU we specify the solution staying at zero in inactive coordinates, without asserting uniqueness at the kink.

On a visited axis orient signs so the local mean has magnitude $F=|\hat\beta_j|$ in the positive direction. Let $u,v$ be the magnitudes of the agreeing and opposing output weights. Their incoming vectors remain $\sqrt q\,u e_j$ and $\sqrt q\,v e_j$. Indeed the incoming axial velocity equals $\sqrt q$ times the respective magnitude velocity on this set, by differentiating the positive power. With $\nu=N_j/n$, direct differentiation gives

$$r=F-A(u^{q+1}-v^{q+1}),\qquad
\dot u=\nu A u^q r,\qquad \dot v=-\nu A v^q r.$$

A zero mean leaves the pair at rest. Otherwise $u$ increases and $v$ decreases while $r>0$. The invariant is $uv=\varepsilon^2$ for ReLU and $u^{-2}+v^{-2}=2\varepsilon^{-2}$ for the cubic, by differentiation. Both magnitudes thus stay positive up to any finite $u\ge\varepsilon$. As a function of $u$, the fitted difference increases strictly from zero to infinity, giving a unique equilibrium. The scalar solution approaches it from below and cannot reach it in finite time by local uniqueness.

**Crossing and order.** At $u=U$ the invariant gives $v=V$ and $D<c/2$. A finite crossing requires and suffices that $r$ is still positive there. The opposing magnitude never crosses. For equal counts the time to $U$ is the integral from $\varepsilon$ to $U$ of $1/(\nu A u^q r)$ with $v$ set by the invariant. This decreases strictly with $F$ wherever finite. Unvisited pairs remain stationary. At the winning coordinate the two contributions are $sc$ and $-sD$. Other coordinates contribute nothing to the loss difference on deletion. Expansion gives the two gains, with strict training positivity since $|\hat\beta_J|>c-D$.

**Sampling error.** The absolute gap is bounded by $c/d$ times the largest coordinate mean error. A centered sign has log moment generating function with value and slope zero at zero and second derivative at most one, since the latter is a variance under exponential reweighting. Thus at argument $t$ it is at most $t^2/2$. Independence and Markov's inequality at $t$ equal to the positive deviation bound each tail of the mean by the exponential of minus $k$ times the squared deviation divided by two. Sum the two tails over all axes. This argument covers the selected axis even though it depends on the labels.

For fair signs the population gain is negative because $D<c/2$. The count of positive labels on one axis equals $i$ with probability $2^{-k}\binom{k}{i}$. No crossing occurs exactly when all the absolute means are at most $c-D$. Independence gives the displayed probability. ∎

> [!notation]
> - $F$, $\nu$, $r$ — magnitude of the local mean, training frequency of the axis and residual in the agreeing orientation.
> - $u$, $v$ — output weight magnitudes of the agreeing and opposing neurons.

## Remarks

Under fair signs on a balanced design the crossing probability can increase with width at a fixed number of visits per axis. At fixed dimension it tends to zero for fair signs as visits grow, by the same tail estimate. These statements concern a first individual contribution threshold in a specially initialized network.
