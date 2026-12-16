---
type: definition
kind: object
summary: The model that gives the probability that one of two options is preferred as the logistic function of the difference of their rewards.
aliases: [Bradley-Terry model, BTL model, Bradley-Terry-Luce model]
source: "[[barreto2025capturing]]"
locator: "Section 2"
review: draft
---

The **Bradley-Terry model of preferences** is the model in which the probability that a judge prefers the option $y$ to the option $y'$ over the context $x$ is the logistic function of the difference of their rewards under one reward function $r$:

$$\mathbb{P}(y \succ y' \mid x) = \operatorname{sigmoid}\bigl(r(x,y) - r(x,y')\bigr),$$

where $\operatorname{sigmoid}$ is the logistic function $t \mapsto 1/(1 + \mathrm{e}^{-t})$. The judge is one user in the per-user form and a population of users in the pooled form; the wiki's [[Chatbot Arena]] fits its scores with it, and [[Direct preference optimization]] derives its loss from it. The model assigns the probability of a preference from the difference of two reward values alone: adding a constant to the reward changes nothing, and only the order and the differences of the rewards carry information.

A **preference classifier** is a function $c$ of the context and the two responses, with values in $[0,1]$, read as the probability it assigns to the first response being preferred; a reward model induces one by $c(x,y,y') = \operatorname{sigmoid}(r(x,y) - r(x,y'))$. A **rater-aware classifier** takes the user as an argument as well, $c(h,x,y,y')$, and reduces to a preference classifier when the user is fixed. A **user-aware classifier class** is a set of rater-aware classifiers, and a **user-agnostic class** is a set of preference classifiers that cannot distinguish between users.

> [!notation]
> - $h$ — a user of the population: the judge whose preference a label records.
> - $r$ — the reward function of the model: a function of the context and the response whose difference sets the probability of a preference.
> - $\operatorname{sigmoid}$ — the logistic function, $t \mapsto 1/(1 + \mathrm{e}^{-t})$. The source writes `\sigma`, which the wiki's notation gives to a standard deviation.

```quote
A common assumption is the Bradley-Terry model: $\mathbb{P}(y\succ y^{\prime}\,|\,x)=\sigma(r(x,y)-r(x,y^{\prime}))$, where $\sigma$ is the sigmoid function [...] Given a context $x\in\mathcal{X}$ and two responses $(y,y^{\prime})\in\mathcal{Y}^{2}$, we can ask a user $h\in\mathcal{H}$ for their preferred option. [...] We encode this outcome with the value $z=1$, and encode the opposite preference as $z=0$.
```

## Remarks

- The quote combines the model as [[barreto2025capturing]] states it in Section 2 with the notation of its Section 2 for a user's preference; the source cites the original model to Bradley and Terry. The likelihood of a parameterized reward under the model is the product over examples of the probability it gives to the observed choice, which is equation (1) of the source and the loss that preference-based RL fits by cross-entropy.
- The model is invariant to an additive constant in the reward; the scale of the reward sets how sharp the probabilities are, which is why pairwise judgments carry no information about the scale of the reward ([[poddar2024personalizing]], Section 4.1).