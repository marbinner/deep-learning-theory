---
type: definition
kind: procedure
aliases: [APMD]
summary: "Policy optimization in rounds: each round makes the current policy the reference of a KL penalty, and trains the next policy to approximate the best policy under that penalty."
axis: [objective, algorithm]
source: "[[huang2026theory]]"
locator: "Section 3.1"
review: draft
---

**Approximate policy mirror descent** (APMD) trains a policy in $T$ rounds, starting from a base model $\mathbb{P}_0 = \mathbb{P}_{\mathrm{base}}$. Round $t$, for $t = 0, \dots, T-1$, has two steps.

1. **Reset the reference.** The current policy $\mathbb{P}_t$ becomes the reference of a Kullback–Leibler penalty with weight $\beta > 0$. The target of the round is the policy that maximizes $J(\mathbb{P}) - \beta \operatorname{KL}(\mathbb{P} \,\Vert\, \mathbb{P}_t)$, where $J(\mathbb{P}) = \mathbb{E}_x\,\mathbb{E}_{z \sim \mathbb{P}(\cdot \mid x)}[r(x,z)]$ is the expected reward and the divergence is averaged over prompts. It is

$$\mathbb{P}^\star_t(z \mid x) \propto \mathbb{P}_t(z \mid x)\, \exp\bigl(r(x,z)/\beta\bigr).$$

2. **Train the next policy** $\mathbb{P}_{t+1}$ by an inner loop to approximate $\mathbb{P}^\star_t$.

The inner loop is left open: any loss and any optimizer will do that ends close enough to the target. Methods of this kind differ in the inner loop and share the reset and the target. If every inner loop hits its target exactly, the policy after $t$ rounds is $\mathbb{P}_t(z \mid x) \propto \mathbb{P}_{\mathrm{base}}(z \mid x) \exp(t\, r(x,z)/\beta)$.

```quote
At each outer iteration $t$, it first resets the reference—the policy to which regularization is anchored—to the most recent policy $\pi_{t}$. This sets the optimization target to $\pi^{\star}_{\eta,{t}}\propto\pi_{t}e^{\eta r}$, the exact mirror descent update to $\pi_{t}$ under KL regularization. [...] APMD then trains the next policy $\pi_{t+1}$ to approximate $\pi^{\star}_{\eta,{t}}$ using an algorithm-specific inner loop. [...] All APMD algorithms perform the reference reset in Step 1 and share the optimization target $\pi^{\star}_{\eta,{t}}$.
```

> [!notation]
> - $z$ — a complete response to a prompt; the source writes it `y`.
> - $r(x,z)$ — the reward of the response $z$ to the prompt $x$.
> - $J(\mathbb{P})$ — the expected reward of the policy $\mathbb{P}$.
> - $T$ — the number of rounds, which is the number of times the reference is reset.
> - $\beta$ — the weight of the Kullback–Leibler penalty; the source writes it as `1/η`, so that its small `η` is a strong penalty.
> - $\mathbb{P}^\star_t$ — the target of round $t$: the policy that maximizes the expected reward less the penalty for leaving $\mathbb{P}_t$.

## Remarks

- In this note and in the statements that build on it, $t$ counts rounds and not gradient steps.
- With exact inner loops neither the expected reward nor the [[response coverage of a policy|response coverage]] gets worse in any round, and the distance to the highest expected reward is at most $\beta/t$ times the logarithm of the response coverage of the base model after $t$ rounds (Section 3.1).
- By the formula for exact inner loops, two responses to a prompt that earn the same reward keep the ratio of their probabilities in every round. This is a property of the target and not of an inner loop that only comes close to it.
- The source calls APMD a meta-algorithm. It treats as instances stylized versions of [[proximal policy optimization]] and [[group relative policy optimization]] with a KL penalty and resets, among them [[PPO-NoClip]], and algorithms that fit log-ratios of probabilities to rewards by a squared loss, as in the training of the Kimi models (Sections 3 and 4). [[Prolonged reinforcement learning (ProRL)|ProRL]] resets its reference in practice, and the source names it as an example.
- The word "descent" is kept although the reward is maximized, as in the literature on policy mirror descent.
