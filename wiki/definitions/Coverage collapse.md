---
type: definition
kind: property
summary: "A run of policy optimization drives the probability of a best response to near zero while the average reward of the policy improves."
source: "[[huang2026theory]]"
locator: "Abstract and Section 1.1"
review: draft
---

A run of policy optimization starts from a pretrained policy, the base model $\mathbb{P}_{\mathrm{base}}$, and has reached the policy $\mathbb{P}_t$ after $t$ steps. Let $J(\mathbb{P}) := \mathbb{E}_x\,\mathbb{E}_{z \sim \mathbb{P}(\cdot \mid x)}[r(x,z)]$ be the expected reward of a policy $\mathbb{P}$. The run shows **coverage collapse** if it drives the probability $\mathbb{P}_t(\mathcal{Z}^\star(x) \mid x)$ of a best response to near zero while $J(\mathbb{P}_t)$ improves. The [[response coverage of a policy|response coverage]] $C(\mathbb{P}_t)$ then becomes far larger than that of the base model: the policy earns more on average and finds the best response less often.

```quote
REINFORCE, the basis for PPO and GRPO, can drive the probability of optimal responses to near zero, even as reward improves. This coverage collapse stalls optimization, and convergence can require exponentially many steps despite having a base model with good coverage. [...] The cause is coverage collapse, in which coverage over optimal responses deteriorates even as reward improves, causing the gradient signal to vanish
```

> [!notation]
> - $J(\mathbb{P})$ — the expected reward of the policy $\mathbb{P}$.

## Remarks

- The source fixes no threshold for "near zero". In its theorem the probability falls exponentially in one over the square root of the accuracy that training reaches in the end ([[Exact policy gradient can make the best response exponentially rare while the reward rises]]).
- With a single prompt, the reward can rise while the best response becomes rarer only if another response earns something in between. If the reward is $1$ for a pass and $0$ for a fail and some response passes, the expected reward is the probability of a best response, so one cannot fall while the other rises. This follows from the definition and is not a statement of the source. With several prompts the reward can rise on some of them while a best response becomes rarer on another.
- Losing one of several equally rewarded responses is not coverage collapse, because the best responses are counted together. What happens to the share of each is the question of [[Diversity under reward optimization]].
- [[Mode collapse (definition)|Mode collapse]] of a generative model compares it with a target distribution that it should reproduce. Here nothing has to be reproduced, and the loss is that of the responses with the highest reward.
