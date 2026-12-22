---
type: assumption
summary: "The policy has one free logit for every response and gives each response a probability proportional to the exponential of its logit."
axis: architecture
implies: ["[[Softmax policy over fixed features with a reward linear in them]]"]
source: "[[huang2026theory]]"
locator: "Theorem 2.1"
review: draft
---

For the one prompt of the problem, the policy has a free logit $\theta_z$ for every complete response $z \in \mathcal{Z}$, and no parameter is shared between responses:

$$\mathbb{P}_\theta(z) = \frac{\exp(\theta_z)}{\sum_{z' \in \mathcal{Z}} \exp(\theta_{z'})}.$$

```quote
Consider the tabular softmax policy class $\Pi_{\Theta}=\{\pi_{\theta}:\pi_{\theta}(y\mid{}x)\propto\exp(\theta_{y}),\ \theta\in\mathbb{R}^{|\mathcal{Y}|}\}$. [...] The objective $J(\pi_{\theta})$ is nonconcave for softmax policies, even without parameter sharing (as in Section 2.1).
```

> [!notation]
> - $z$ — a complete response to the prompt; the source writes it `y`.
> - $\mathcal{Z}$ — the set of possible responses.

## Remarks

- The class contains every distribution over the responses that gives each a positive probability, so nothing that goes wrong in training is a matter of what the policy can represent.
- It is the case of a [[softmax policy over fixed features with a reward linear in them]] in which every response has a feature of its own; every reward is linear in such features (Section 2.2).
- A response is one unit. A language model writes it token by token, and its responses share all parameters.
