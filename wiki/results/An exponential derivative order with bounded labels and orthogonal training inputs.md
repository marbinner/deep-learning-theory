---
type: result
summary: "Networks of fixed depth and polynomial width can match exponentially many initial derivatives in the sample size and all training predictions, yet finish over two apart on a unit probe."
kind: theorem
rigor: proved
assumes: ["[[Balanced linear paths with positive initial factors]]", "[[Training examples linked by pairs of input coordinates]]", "[[Only the first training residual is initially nonzero]]", "[[Squared loss]]", "[[Gradient flow (definition)]]", "[[Infinite training time]]"]
models: ["[[Deep linear network]]", "[[Diagonal linear network]]"]
quantity: ["[[Derivative order for predicting an unseen output]]"]
uses: ["[[Neural tangent kernel (definition)]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Predicting the learned function from early training]]", "[[Deep linear network]]", "[[Diagonal linear network]]"]
review: draft
---

For any fixed depth $L\ge3$, two networks can agree on their initial functions and exponentially many time derivatives in the number of training examples. They can even have the same initial tangent kernel and the same training predictions forever, yet give answers more than two apart on the same unit probe.

Use [[Balanced linear paths with positive initial factors]] with [[Training examples linked by pairs of input coordinates]] at $\psi=1$, and [[Only the first training residual is initially nonzero]]. Set

$$a=L-2,\qquad \gamma=L/a,\qquad
M=65536\left\lceil\frac{(8n)^{(2L-2)/a}}{65536}\right\rceil,\qquad m=2nM.$$

Train by [[Gradient flow (definition)|gradient flow]] at speed $M$ on half the sum of the [[Squared loss|squared errors]]. For every $n\ge2$ there are fixed positive labels with $\lVert y\rVert<4$ and two admissible starts on that same sample with the following properties.

- The initial functions and their time derivatives through order $2^{n+1}-3$ agree on **all** inputs.
- The largest $M/65536$ initial path values in each group agree with multiplicities. The full multiset of initial weights in every layer agrees when pooled over the groups.
- The [[Neural tangent kernel (definition)|tangent kernels]] agree on all input pairs at initialization. Both training predictions and the tangent kernels on training pairs agree throughout training.
- Both predictors interpolate at [[Infinite training time|convergence]], but their predictions on $x'$ differ by more than two.

Thus for tolerance two or smaller the [[Derivative order for predicting an unseen output]] is at least $2^{n+1}-2$ on these problems, even given all the additional information above apart from the probe predictions. The exponent is in the sample size. The width is $\Theta_L(n^{3+2/(L-2)})$. The rows of $X$ are orthogonal with lengths $\sqrt{2}$ and $2$. The construction allows small initial weights that tend to zero.

> [!notation]
> - $a$, $\gamma$ — depth minus two and the exponent of the response denominator.
> - $P_j$, $v$ — coefficient response in group $j$ and its scalar argument.

## Proof

Use the notation and recursion of [[How derivative orders propagate along a chain of training examples]]. In particular the two coefficients $A_{i,\pm}$ are response functions $P_{i,\pm}$ of the arguments $v_{i,\pm}=\zeta_i\pm\zeta_{i+1}$, where $\zeta$ is the integrated residual and $\zeta_{n+1}=0$. Write $T_i=A_{i,+}+A_{i,-}$.

**Groups before the last.** Use the following two groups for every pair $1\le i<n$, in both networks. The minus group has one copy of $z_+$, with every other value equal to $Z_0$. The plus group has all its values equal to $Z_1$, where

$$Z_0=\frac{z_+}{(8n)^{1/a}},\qquad
Z_1=\left(\frac{z_+^{2L-2}+(M-1)Z_0^{2L-2}}{M}\right)^{1/(2L-2)}
\le \frac{z_+}{(4n)^{1/a}}.$$

The inequality follows by bounding the two contributions inside the power separately by $z_+^{2L-2}(8n)^{-(2L-2)/a}$. The two response slopes at zero agree because they are $L$ times the average of the $(2L-2)$-nd powers. Strict concavity of the power $L/(2L-2)$ gives $A_{i,+}(0)>A_{i,-}(0)$. Strict convexity of the power $(3L-4)/(2L-2)$ gives a strictly larger second response derivative in the minus group.

**Two possible final groups.** Describe each group in identical blocks of $65536$ slots. Each block has one copy of $z_+$. We specify the other $65535$ slots by their normalized values $\omega=(z/z_+)^L$, so $\omega\in(0,1)$. Set

$$\delta=z_+^a(4\cdot65536)^{-1/\gamma},\qquad
Z=z_+\left(1-\frac{\delta}{100L}\right),\qquad
\alpha=\frac{2L-2}{L}.$$

In the first group eight of these slots are at $z=Z$, with every remaining slot at $\omega=1/100$. Write $\mu$ for the average of $\omega$ over the $65535$ slots. Then $0.01<\mu<0.011$.

In the second group we match this average and the average of $\omega^\alpha$ using only $\omega\le1/5$. Take a fraction $\xi=2048/65535$ of the slots at a value $D$ ranging from $\mu$ to $1/5$, and put the rest at $(\mu-\xi D)/(1-\xi)$. This is positive throughout. At $D=\mu$ the average power is strictly below that of the first group by strict convexity. At $D=1/5$ it exceeds $\mu^\alpha$ by at least

$$\frac29\,\xi(1/5-\mu)^2>0.00024,$$

since the second derivative of $\omega^\alpha$ is at least $4/9$ on $(0,1]$, giving this bound by a quadratic lower estimate at the mean. The first group's average power exceeds $\mu^\alpha$ by at most $8/65535<0.00013$, since its many smaller entries are below the mean. Continuity supplies the required $D$.

The two final groups thus have equal coefficients and response slopes at zero. Put the first in position $(n,+)$ and the second in $(n,-)$ for one start and swap them for the other. The top values agree as claimed, including the multiplicity of the maximum in each group. The swap preserves all pooled layer multisets.

> [!notation]
> - $T_i$, $Z_0$, $Z_1$ — sum of the two coefficients at row $i$ and smaller initial values in the minus and plus groups before the final pair.
> - $\omega$, $\delta$, $Z$ — normalized initial power, lower bound on the final denominator at $z_+$ and value just below $z_+$.
> - $\alpha$, $\mu$, $\xi$, $D$ — power for matching slopes, mean in the slots after removing the maximum, fraction assigned to the larger value in the second group and that value.

**A single labeled sample.** The starts have the same initial coefficient vector. Fix the labels at

$$y_1=3,\qquad
y_i=T_i(0)+A_{i-1,+}(0)-A_{i-1,-}(0)\quad(2\le i\le n).$$

These numbers are specified by the common construction independently of the swap. They are positive by the strict power inequality. Also

$$\sum_{i=2}^n y_i\le 3(n-1) z_+^L/(4n)^\gamma+2 z_+^L<1.$$

Indeed before the last pair both initial coefficients are at most $Z_1^L$, and in the last pair both are at most $z_+^L$. Thus $\lVert y\rVert<4$. The initial residual is positive in the first row and zero in the others.

**Agreement of the observations.** The two final columns of $X$ coincide and both final groups see argument $\zeta_n$. Hence interchanging their responses leaves the entire differential equation $\dot\zeta=y-XA$ unchanged. By uniqueness the integrated residuals and all training predictions coincide. The earlier pairs agree as functions of time. At any time the tangent kernel on inputs $x,\tilde x$ is

$$\sum_j x^{(j)}\tilde x^{(j)}
\frac{L}{M^2}\sum_{k=1}^M
\left(\theta^{(1)}_{jk}(t)\right)^{2L-2},$$

where superscripts on inputs index coordinates. This follows by differentiating the product along each path, whose factors remain equal. The initial kernels agree by the matched powers. On training pairs the last two coordinates enter with equal multipliers, so the kernels continue to agree.

The first unequal positive response order in every earlier pair is two. Thus the integrated residual $\zeta_n$ starts at order $\nu_n=2^n-1$. Since the final two responses match at zero in both value and slope, their difference is $O(\zeta_n^2)$ at this argument near zero. The two predictors are smooth and their difference on each fixed input is $O(t^{2\nu_n})$, giving the claimed order.

> [!notation]
> - $\tilde x$ — second input to the tangent kernel.

**Contribution of the last pair.** By the propagation result both starts converge and interpolate. Suppress the time arguments for terminal values and put $V=1/(a z_+^a)$. Each minus group contains $z_+$, so $\zeta_i-\zeta_{i+1}<V$ for all $i$. Therefore $\zeta_i<(n-i+1)V$, giving $v_{i,+}<2nV$ before the final pair. Since $Z_1^a\le z_+^a/(4n)$, each such plus group has

$$A_{i,+}\le 2^\gamma Z_1^L\le z_+^L/(2n)^\gamma.$$

Adding the interpolation equations for the rows yields

$$2.9<3-2(n-1)z_+^L/(2n)^\gamma
\le T_n=\sum_{i=1}^n y_i-2\sum_{i=1}^{n-1}A_{i,+}<4.$$

In particular $\zeta_n>0$, since $T_n(0)\le2 z_+^L$. The common maxima contribute at least $z_+^L(1-a\zeta_n z_+^a)^{-\gamma}/65536$, so $1-a\zeta_n z_+^a\ge\delta$.

**Probe gap.** For a path at $Z$ its contribution divided by that at $z_+$ is at least

$$\left(1-\frac{\delta}{100L}\right)^L
\left(1+\frac{a}{100L}\right)^{-\gamma}
\ge(99/100)^2>0.98.$$

Indeed the denominator before exponentiation increases by at most $1-(Z/z_+)^a\le a\delta/(100L)$, and the final inequalities follow from the tangent bounds at zero using $a\gamma=L$.

Call the contribution to $T_n$ other than the two maxima and eight values at $Z$ per block $E$. These remaining slots all have $\omega\le1/5$, so $(z/z_+)^a=\omega^{1/\gamma}\le (1/5)^{1/3}<0.6$. Their denominators before exponentiation exceed $0.4$, and the mean normalized power in each block after removing its maximum is $\mu<0.011$. Thus

$$E\le 2 z_+^L\,0.011/(0.4)^3<0.019.$$

Each of the ten slots per block excluded from $E$ contributes at most as much as a maximum. The two common maxima cancel in the difference, so the eight almost maximal values give a probe gap of at least

$$0.98\frac{8}{10}(T_n-E)-E>2.$$

This proves the result. ∎

> [!notation]
> - $V$, $E$ — pole for the largest allowed path value and contribution remaining after the ten specified slots per block are removed.

## Remarks

The labels, probe and training inputs are shared by both runs. The design and the number of examples change with the size of the network. The bound concerns specially chosen starts of a sparse linear architecture. It does not assign a probability to such pairs under random initialization, or bound the effect of observing weights with their coordinate assignments.
