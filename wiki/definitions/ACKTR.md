---
type: definition
kind: procedure
family: rl-algorithm
aliases: [Actor Critic using Kronecker-Factored Trust Region]
summary: "An actor-critic policy-gradient method that preconditions the updates of the policy and the value function by a Kronecker-factored approximation to the curvature and bounds the change of the policy by a trust region."
axis: algorithm
source: "[[wu2017scalable]]"
locator: "Abstract; Sections 3.1-3.2"
approach: actor-critic
on-policy: true
value-function: true
world-model: false
trust-region: constraint
baseline: critic
action-space: [discrete, continuous]
built-from: "[[Advantage actor-critic]]"
review: draft
---

**Actor-critic using Kronecker-factored trust region** (ACKTR) is an actor-critic policy-gradient method that takes the [[Natural policy gradient|natural-gradient]] step for the policy and for the value function, with the [[Fisher information matrix]] replaced by its [[Kronecker-factored approximate curvature|Kronecker-factored]] approximation $\hat F$ (K-FAC), and scales the policy step so that the Kullback-Leibler divergence between the old and the new policy is at most a radius $\delta$. With $\mathbb{P}_\theta(\cdot \mid s)$ the distribution over actions of the policy in state $s$ and $J(\theta)$ the expected discounted return, the natural-gradient direction is $\Delta = \hat F^{-1} \nabla_\theta J(\theta)$ and the parameters follow

$$\theta \leftarrow \theta + \eta \, \Delta, \qquad \eta = \min\left(\eta_{\max}, \sqrt{\frac{2\delta}{\Delta^\top \hat F \Delta}}\right),$$

where $\eta_{\max}$ is the largest step size and $\delta$ is the trust-region radius. The direction of the policy gradient is weighted by an estimate of the advantage, the $k$-step return less the value estimate, as in [[Advantage actor-critic]]. The critic is trained by the same construction: its squared-error loss is treated as a Gaussian likelihood, whose Fisher matrix is the Gauss-Newton matrix, and K-FAC approximates that matrix too.

> [!notation]
> - $s$ — a state of the environment.
> - $J$ — the expected discounted return of the policy.
> - $\hat F$ — the K-FAC approximation to the curvature matrix: the Fisher information matrix of the policy, or the Fisher of the joint distribution of the action and the value output when the two networks share layers.
> - $\delta$ — the radius of the trust region.
> - $\eta_{\max}$ — the largest step size that the trust-region rule allows.
> - $\Delta$ — the natural-gradient direction, $\hat F^{-1}\nabla_\theta J(\theta)$; the source writes it as `Δθ`.

```quote
In this work, we propose to apply trust region optimization to deep reinforcement learning using a recently proposed Kronecker-factored approximation to the curvature. We extend the framework of natural policy gradient and propose to optimize both the actor and the critic using Kronecker-factored approximate curvature (K-FAC) with trust region; hence we call our method Actor Critic using Kronecker-Factored Trust Region (ACKTR).
```

## Remarks

- The source writes the policy as `π`, the parameters as `θ`, the natural-gradient direction as `Δθ`, the approximate Fisher as `F̂` and the trust-region radius as `δ`. This note writes the policy as $\mathbb{P}_\theta(\cdot \mid s)$, because $\pi$ is the wiki's circle constant, and it writes the direction as $\Delta$.
- The source's step size is $\min(\eta_{\max}, \sqrt{2\delta / (\Delta^\top \hat F \Delta)})$, which is the form above with $\Delta = \hat F^{-1}\nabla_\theta J(\theta)$.
- When the actor and the critic share their lower layers, the source forms the Fisher matrix of the joint distribution of the action and the value output, assuming the two outputs independent, and applies one K-FAC update to both.
- The source follows [[Advantage actor-critic|A3C]] for the advantage and for the value-function update, and uses entropy regularization with weight 0.01 in its Atari experiments. It compares ACKTR with [[Advantage actor-critic|A2C]] and with [[Trust region policy optimization|TRPO]] on Atari and MuJoCo.
