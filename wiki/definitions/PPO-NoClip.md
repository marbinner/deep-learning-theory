---
type: definition
kind: procedure
summary: "A stylized PPO without clipping: each round draws one batch from the current policy and takes several gradient steps on it with importance weights and a KL penalty to that policy."
axis: [objective, algorithm]
implies: ["[[Approximate policy mirror descent]]"]
source: "[[huang2026theory]]"
locator: "Section 3.2, Algorithm 1"
review: draft
---

**PPO-NoClip** is the instance of [[approximate policy mirror descent]] whose inner loop is gradient ascent on a reused batch. Round $t$ draws $B$ prompts $x_i$ and one response $z_i \sim \mathbb{P}_t(\cdot \mid x_i)$ to each. Starting from the parameters $\theta_t$ of $\mathbb{P}_t$, it takes $k$ steps $\theta \leftarrow \theta + \eta\, \hat g(\theta)$ with

$$\hat g(\theta) = \frac{1}{B}\sum_{i=1}^{B} \omega_i(\theta)\, \nabla_\theta \log \mathbb{P}_\theta(z_i \mid x_i)\, \bigl(r(x_i,z_i) - \beta \log \omega_i(\theta)\bigr), \qquad \omega_i(\theta) = \frac{\mathbb{P}_\theta(z_i \mid x_i)}{\mathbb{P}_t(z_i \mid x_i)}.$$

This estimates the gradient of the expected reward less $\beta$ times the Kullback–Leibler divergence of $\mathbb{P}_\theta$ from $\mathbb{P}_t$. The policy after the $k$ steps is $\mathbb{P}_{t+1}$: the reference, the sampling policy and the starting point of the next round.

```quote
In each outer iteration $t$, PPO-NoClip aims to maximize the KL-regularized objective with reference $\pi_{t}$, [...] To optimize this objective, the inner loop of PPO-NoClip performs $K$ steps of full-batch gradient ascent, starting from $\pi_{t}^{0}=\pi_{t}$. It reuses a pre-collected batch of $N$ prompt-response pairs from $\pi_{t}$ to estimate these gradients [...] At inner step $k$, the estimated gradient uses importance weights $\pi_{t}^{k}(y\mid{}x)/\pi_{t}(y\mid{}x)$ to correct for distribution shift between the learner $\pi_{t}^{k}$ and the sampling policy $\pi_{t}$
```

> [!notation]
> - $\hat g$ — the estimate of the gradient of the penalized expected reward, computed from the batch of the round.
> - $\omega_i$ — the importance weight of response $i$: its probability under the policy being trained over its probability under the policy that drew it.

## Remarks

- The algorithm is made for analysis. Unlike [[proximal policy optimization]] and [[group relative policy optimization]] as they are used, it does not clip the importance weights, it uses rewards and not estimated advantages, and it treats a response as one unit and not as a sequence of tokens.
- At the first step of a round every weight $\omega_i$ is $1$ and its logarithm is $0$, so the penalty has no effect on that step. With $k=1$ the algorithm is therefore plain policy gradient on the reward, whatever the weight $\beta$. This follows from the formula. The guarantees of the source need many inner steps.
- The source writes the number of steps in a round as `K`, the batch size as `N`, the learning rate as `α` and the inverse penalty weight $1/\beta$ as `η`.
