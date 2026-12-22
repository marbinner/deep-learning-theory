---
type: assumption
summary: "Training maximizes the expected reward less a weight times the KL divergence of the policy from the base model; the weight is any number from zero up, and the base model stays the reference throughout."
axis: objective
source: "[[huang2026theory]]"
locator: "Section 2.1"
review: draft
---

Training maximizes

$$\mathcal{J}(\theta) = J(\mathbb{P}_\theta) - \beta \operatorname{KL}(\mathbb{P}_\theta \,\Vert\, \mathbb{P}_{\mathrm{base}}),$$

where $J(\mathbb{P}) = \mathbb{E}_x\,\mathbb{E}_{z \sim \mathbb{P}(\cdot \mid x)}[r(x,z)]$ is the expected reward of a policy and the second term is a penalty for leaving the base model, with the divergence averaged over prompts. The weight $\beta \ge 0$ is arbitrary and constant. With $\beta = 0$ the objective is the expected reward alone. The reference of the penalty is the base model from the first step to the last.

```quote
We also allow KL regularization to the base model, with regularization parameter $\eta\in(0,\infty]$, giving the objective [...] where $\eta=\infty$ recovers the unregularized objective $J$.
```

> [!notation]
> - $z$ — a complete response to a prompt; the source writes it `y`.
> - $r(x,z)$ — the reward of the response $z$ to the prompt $x$.
> - $J(\mathbb{P})$ — the expected reward of the policy $\mathbb{P}$.
> - $\beta$ — the weight of the Kullback–Leibler penalty; the source writes it as `1/η`.
> - $\mathcal{J}$ — the objective that training maximizes, as a function of the parameters.

## Remarks

- For $\beta > 0$ the policy that maximizes the objective over all policies is proportional to $\mathbb{P}_{\mathrm{base}}(z \mid x) \exp(r(x,z)/\beta)$. It gives the best responses at least the probability that the base model gives them. What the path of training does on the way there is another matter.
- Methods that reset the reference during training, such as [[approximate policy mirror descent]], do not meet this condition.
