---
type: definition
kind: quantity
aliases: [Response coverage]
summary: "The average over prompts of one over the probability that a policy gives a response with the highest reward: how many responses must be drawn to see a best one."
source: "[[huang2026theory]]"
locator: "Definition 1.1"
review: draft
---

A policy $\mathbb{P}$ gives each prompt $x$ a distribution $\mathbb{P}(\cdot \mid x)$ over a set $\mathcal{Z}$ of complete responses, and a response $z$ to $x$ earns the reward $r(x,z)$. Let $\mathcal{Z}^\star(x)$ be the set of responses to $x$ with the highest reward, the best responses. With the prompt $x$ drawn from the distribution of prompts, the **response coverage** of the policy is

$$C(\mathbb{P}) := \mathbb{E}_x\left[\frac{1}{\mathbb{P}(\mathcal{Z}^\star(x) \mid x)}\right].$$

For one prompt, $1/\mathbb{P}(\mathcal{Z}^\star(x) \mid x)$ is the expected number of independent draws until the first best response, and $C(\mathbb{P})$ is its average over the prompts. It is at least $1$, and a smaller value is better.

```quote
For any prompt $x\in\mathcal{X}$, let $\mathcal{Y}^{\star}_{x}\vcentcolon={}\left\{y\in\mathcal{Y}:r(x,y)=\max_{y^{\prime}}r(x,y^{\prime})\right\}$ denote the set of optimal responses. Then the response coverage of a policy $\pi$ is measured by [...] For a policy $\pi$ and prompt $x$, the expected number of generations needed to observe an optimal response is $\pi(\mathcal{Y}^{\star}_{x}\mid{}x)^{-1}$, and $\mathcal{C}_{\pi}$ averages this cost over prompts. Smaller values of $\mathcal{C}_{\pi}$ indicate better response coverage, meaning that fewer generations are needed to find an optimal response.
```

> [!notation]
> - $z$ — a complete response to a prompt; the source writes it `y`.
> - $\mathcal{Z}$ — the set of possible responses.
> - $r(x,z)$ — the reward of the response $z$ to the prompt $x$.
> - $\mathcal{Z}^\star(x)$ — the best responses to the prompt $x$: those with the highest reward.
> - $C(\mathbb{P})$ — the response coverage of the policy $\mathbb{P}$.

## Remarks

- The number goes up when the policy finds a best response less often. "Good coverage" therefore means a small $C$.
- The quantity counts all best responses together. A policy that keeps one of several equally good responses and drops the others can have the best possible value, $C=1$. It does not measure diversity among them.
- It is not the [[coverage of repeated sampling]], which is the share of problems that $k$ samples solve. The two are related: averaged over prompts, the probability that $k$ independent draws all miss a best response is at most $C(\mathbb{P})/k$ (Section 1.3).
- One prompt to which the policy never gives a best response makes $C$ infinite.
- The source writes a policy as `π`, which is the circle constant in this wiki, and the coverage as `C_π`.
