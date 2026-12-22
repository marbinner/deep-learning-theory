---
type: assumption
summary: "The logit of a response is a linear function of a fixed feature vector of prompt and response, and the reward is linear in the same features."
axis: [architecture, target]
source: "[[huang2026theory]]"
locator: "Assumption 2.1"
review: draft
---

Every pair of a prompt and a response has a fixed feature vector $\psi(x,z) \in \mathbb{R}^p$. The policy is a softmax of linear logits, and the reward is linear in the same features:

$$\mathbb{P}_\theta(z \mid x) = \frac{\exp(\psi(x,z)^\top \theta)}{\sum_{z' \in \mathcal{Z}} \exp(\psi(x,z')^\top \theta)}, \qquad r(x,z) = \psi(x,z)^\top \theta^\star$$

for some $\theta^\star \in \mathbb{R}^p$. Only $\theta$ is trained. The size of the problem is measured by the product $M := \max_{x,z} \lVert \psi(x,z) \rVert \cdot \lVert \theta^\star \rVert$, which is at least the largest absolute reward.

```quote
For a fixed feature map $\phi:\mathcal{X}\times\mathcal{Y}\rightarrow\mathbb{R}^{d}$, the policy class is [...] Here, $y\in\mathcal{Y}$ denotes a complete response consisting of a sequence of tokens. The reward function is linear in the same features, meaning there exists some $\theta_{\star}\in\mathbb{R}^{d}$ such that
```

> [!notation]
> - $z$ — a complete response to the prompt; the source writes it `y`.
> - $\mathcal{Z}$ — the set of possible responses.
> - $r(x,z)$ — the reward of the response $z$ to the prompt $x$.
> - $\psi$ — the fixed feature map of prompt and response; the source writes it `φ`.
> - $M$ — the largest norm of a feature vector times the norm of $\theta^\star$; the source writes it `B`.

## Remarks

- The source reads the condition as a model of post-training in which weights over the frozen features of the base model are fine-tuned (Section 2.2).
- The policy and the reward are tied together. If $\mathbb{P}_\theta$ is in the class, so is the policy proportional to $\mathbb{P}_\theta(z \mid x)\exp(r(x,z))$, with parameters $\theta + \theta^\star$, and the same holds for any multiple of the reward. The targets of [[approximate policy mirror descent]] therefore stay in the class. A reward that the features cannot express is not covered.
- The expected reward is not concave in $\theta$ under this condition (Section 2.2).
