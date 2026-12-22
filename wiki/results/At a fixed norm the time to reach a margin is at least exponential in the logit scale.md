---
type: result
summary: Under the cross-entropy loss, gradient flow at a fixed parameter norm needs a time to raise the normalized margin of a homogeneous network to a given value that grows at least exponentially in that value times the logit scale.
rigor: proved
kind: theorem
assumes: ["[[Gradient flow on a sphere of fixed parameter norm]]", "[[Homogeneous network]]", "[[Twice continuously differentiable network output]]", "[[Cross-entropy loss]]", "[[No explicit regularization]]"]
uses: ["[[At a fixed norm the path of gradient flow depends on the norm and the temperature through the logit scale alone]]"]
independent-of: [data, target, initialization, regime]
provenance: original
author: "Claude Opus 5.6"
date: "2026-12-22"
about: ["[[Grokking]]"]
review: draft
---

Let a classifier with $C\ge2$ classes be [[Homogeneous network|homogeneous]] of order $L$, with scores $f(x;\theta)$ that are twice continuously differentiable in $\theta$ away from the origin. Here $L$ is the order and not the number of layers: a two-layer network with a quadratic activation has order 3. Train it on $n$ examples with the [[Cross-entropy loss|cross-entropy loss]] $\mathcal{L}$ of its scores divided by a temperature $\tau>0$, by [[Gradient flow on a sphere of fixed parameter norm|gradient flow at the fixed norm]] $r$. Write $\kappa=r^L/\tau$ for the logit scale, and let $G$ be the largest operator norm of the Jacobian matrix of the scores $f(x_i;u)$ in $u$, over unit vectors $u$ and training inputs $x_i$. Then at every time $T$

$$\frac{1}{\mathcal{L}(\theta_T)} \;\le\; \frac{1}{\mathcal{L}(\theta_0)}+\frac{2\,G^2\kappa^2}{r^2}\,T .$$

A large margin at a large logit scale means a small loss, and so a long time. Let

$$\bar\gamma(u) = \min_{i}\Bigl(f(x_i;u)_{y_i}-\max_{k\ne y_i}f(x_i;u)_k\Bigr)$$

be the normalized margin of a direction $u$, and let $\gamma_0$ be the larger of zero and the normalized margin of the start. If the direction at time $T$ has a normalized margin of at least $\gamma$, then

$$T \;\ge\; \frac{r^2}{2\,G^2\kappa^2}\left(\frac{\mathrm{e}^{\kappa\gamma}}{C-1}-2n\,\mathrm{e}^{\kappa\gamma_0}\right).$$

This says something once $\kappa(\gamma-\gamma_0)>\log(2n(C-1))$. For fixed $\gamma>\gamma_0$, the time to reach the margin therefore grows at least like $\mathrm{e}^{\gamma r^L/\tau}$ in the norm, up to powers of $r$ and $\tau$. It may be infinite: the flow need not reach the margin at all.

> [!notation]
> - $C$ — the number of classes.
> - $\tau$ — the temperature: a fixed positive number that divides the scores before the loss.
> - $\kappa$ — the logit scale $r^L/\tau$.
> - $u$ — a direction of the parameters: a unit vector in $\mathbb{R}^p$.
> - $\bar\gamma(u)$ — the normalized margin: the smallest margin on the training set at the norm one.
> - $\gamma_0$ — the normalized margin of the start, or zero if that is negative.
> - $\gamma$ — the normalized margin that is reached.
> - $G$ — the largest operator norm, over unit vectors $u$ and training inputs $x_i$, of the Jacobian matrix of the scores $f(x_i;u)$ in $u$.
> - $T$ — the time of the flow.

## Proof

By the [[At a fixed norm the path of gradient flow depends on the norm and the temperature through the logit scale alone|dependence on the logit scale alone]] the flow at the norm $r$ is, with time divided by $r^2$, the flow $v_t$ at the norm one with the scores $\kappa f$. It is enough to prove both bounds for $v_t$, without the factor $r^2$. Let $\zeta_i(v)$ be the loss on example $i$ and $\Lambda(v)=\frac1n\sum_i\zeta_i(v)$. The Jacobian matrix is continuous on the unit sphere, which is compact, so $G$ is finite.

**The gradient is at most of the size of the loss.** Let $q_i\in\mathbb{R}^C$ be the softmax of $\kappa f(x_i;v)$ and $e_{y_i}$ the unit vector of the label. The derivative of $\zeta_i$ in the scores is $q_i-e_{y_i}$, and

$$\lVert q_i-e_{y_i}\rVert^2=(1-q_{i,y_i})^2+\sum_{k\ne y_i}q_{i,k}^2\le 2(1-q_{i,y_i})^2 ,$$

since the other probabilities are nonnegative and add up to $1-q_{i,y_i}$. Also $1-q_{i,y_i}=1-\mathrm{e}^{-\zeta_i}\le\zeta_i$. The Jacobian matrix of $\kappa f(x_i;v)$ has operator norm at most $\kappa G$, so

$$\lVert\nabla\Lambda(v)\rVert\le\frac1n\sum_i\kappa G\sqrt2\,\zeta_i(v)=\sqrt2\,\kappa G\,\Lambda(v).$$

**The reciprocal of the loss grows at most linearly.** Along the flow, $\frac{\mathrm{d}}{\mathrm{d}t}\Lambda(v_t)$ is minus the squared norm of the tangential part of the gradient, which is at most $\lVert\nabla\Lambda\rVert^2$. The cross-entropy loss is positive, so

$$\frac{\mathrm{d}}{\mathrm{d}t}\frac{1}{\Lambda(v_t)}\le\frac{\lVert\nabla\Lambda(v_t)\rVert^2}{\Lambda(v_t)^2}\le2\kappa^2G^2 .$$

Integrating from $0$ to a time $T$ gives the first bound.

**The two ends.** If $\bar\gamma(v_{T})\ge\gamma$, every example has $\zeta_i\le\log\bigl(1+(C-1)\mathrm{e}^{-\kappa\gamma}\bigr)\le(C-1)\mathrm{e}^{-\kappa\gamma}$, so $1/\Lambda(v_{T})\ge\mathrm{e}^{\kappa\gamma}/(C-1)$. At the start some example has a margin of at most $\gamma_0$, so its loss is at least $\log(1+\mathrm{e}^{-\kappa\gamma_0})\ge\frac12\mathrm{e}^{-\kappa\gamma_0}$, because $\log(1+s)\ge s/2$ for $s\in[0,1]$. Hence $1/\Lambda(v_0)\le2n\,\mathrm{e}^{\kappa\gamma_0}$. Putting both into the first bound and solving for $T$ gives the second. ∎

> [!notation]
> - $\Lambda$ — the training objective as a function of the direction, at the norm one and with the scores $\kappa f$.
> - $\zeta_i$ — the loss on example $i$.
> - $q_i$ — the probabilities that the softmax gives to the classes on example $i$.
> - $e_{y_i}$ — the unit vector of the label of example $i$.
> - $v_t$ — the direction at time $t$ of the flow at the norm one.
> - $s$ — a number between 0 and 1.

## Remarks

- **What it says about grokking.** The theorem is about a margin on the training set and not about the test error. Suppose that a network generalizes only in directions whose normalized margin exceeds that of the first fit by a gap that is the same at every held norm. Then the delay at a held norm grows at least exponentially in $r^L$. Whether that is so has to be measured: [[In a quadratic network the grokking delay at a fixed norm grows exponentially in the cube of the norm]] does it for one network.
- **How loose it is.** In the network of that experiment $G^2=16/3$, and in its four runs the measured delays are $2\cdot10^8$ to $5\cdot10^8$ times the first bound, with the training loss at the two ends of the delay. The second bound, in terms of the margin, is weaker still. It says nothing at the norm 32, and at the norms 40 and 48 the delays are $7\cdot10^9$ to $1.6\cdot10^{10}$ times as long. In other seeds the factor over the first bound is larger, up to $10^{10}$ in the slowest. The proof is wasteful in three places. It takes the largest Jacobian matrix over all directions, which is reached only when a single unit has all of the norm and has it on the weights of a single pair of residues. It adds up the gradients of the examples as if they all pointed the same way. And it uses the whole gradient, of which the flow follows the tangential part only. What the experiment supports is the dependence on the norm: in the four runs of the experiment the factor hardly changes while the delay grows by eight orders of magnitude.
- **Where the exponential comes from.** Once the examples are fitted, the gradient of the cross-entropy loss is as small as the loss, which is exponentially small in the logit scale. For half the squared distance to the label the same steps give $\lVert\nabla\Lambda\rVert\le\kappa G\sqrt{2\Lambda}$, so $\log\Lambda$ falls at a rate of at most $2\kappa^2G^2$. That gives no bound that is exponential in the logit scale.
- **Adaptive optimizers.** The proof uses that the speed of the parameters is the size of the gradient. AdamW divides by a running size of the gradient, so the theorem does not cover the delays measured with it, such as those in [[Clamping the weight norm after memorisation makes grokking delay exponential in the held norm]]. The authors of that experiment leave a derivation of the exponent they measure to later work ([[khanh2026weightnorm]], Section 6). This is not one.
- **Earlier work.** That the gradient is bounded by the loss, and the loss therefore from below, is the step by which [[lyu2020gradient]] (Appendix D.2) bound the training loss of a homogeneous network whose norm is free, for which [[The training loss and the parameter norm of a homogeneous network follow tight rates]]. [[lyu2023dichotomy]] (Lemma C.7) use the same inequality with weight decay. At a fixed norm the step is simpler, and what is added is the reading as a time to a margin at a given logit scale. The gradient flow of a homogeneous network whose layers are held at a fixed scale, with the exponential loss, is in [[banburski2019theory]] (Section 4.2), who study where it stops and not how long it takes. [[gupta2021logit]] (Section 2.2) describe the effect in words: when weights and logits are large, the gradient is so small that a network hardly leaves a solution that generalizes poorly. That the delay follows the size of the logits under the cross-entropy loss and not under the squared loss was found in experiments by [[khanh2026logit]].
