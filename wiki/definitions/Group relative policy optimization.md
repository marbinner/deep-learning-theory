---
type: definition
kind: procedure
family: rl-algorithm
aliases: [GRPO]
summary: "A policy gradient that replaces PPO's learned value function with the mean reward of a group of outputs sampled for the same question."
axis: algorithm
variant-of: "[[Proximal policy optimization]]"
source: "[[shao2024deepseekmath]]"
locator: "Section 4.1.1, Equation (3)"
approach: policy-gradient
on-policy: true
value-function: false
trust-region: clipping
baseline: group-mean
action-space: discrete
review: draft
---

**Group relative policy optimization** (GRPO) is a policy-gradient algorithm for training a language model on a reward, in which the baseline of the policy gradient is the mean reward of a group of outputs sampled for the same question, so that no value function is learned. For a question $q$ it samples a group of $G$ outputs $c_1, \dots, c_G$ from the old policy $\mathbb{P}_{\theta_{\text{old}}}$, the policy before the update, scores each output with a reward model to obtain the rewards $r_1, \dots, r_G$, and maximizes

$$\mathcal{J}(\theta) = \mathbb{E}\left[\frac{1}{G}\sum_{i=1}^{G}\frac{1}{\lvert c_i \rvert}\sum_{t=1}^{\lvert c_i \rvert}\left(\min\left(\rho_{i,t}\hat A_{i,t},\ \operatorname{clip}\left(\rho_{i,t}, 1-\varepsilon, 1+\varepsilon\right)\hat A_{i,t}\right) - \beta \operatorname{KL}\left(\mathbb{P}_\theta(\cdot \mid q, c_{i,<t}) \,\Vert\, \mathbb{P}_{\theta_{\text{ref}}}(\cdot \mid q, c_{i,<t})\right)\right)\right],$$

where the expectation is over the questions and over the group sampled from the old policy, the ratio of the token probabilities is

$$\rho_{i,t} = \frac{\mathbb{P}_\theta(c_{i,t} \mid q, c_{i,<t})}{\mathbb{P}_{\theta_{\text{old}}}(c_{i,t} \mid q, c_{i,<t})},$$

and, when the reward is given once at the end of each output, the advantage of every token of output $i$ is the reward of the output normalized within the group,

$$\hat A_{i,t} = \frac{r_i - \bar r}{\hat \sigma_r},$$

with $\bar r$ the mean and $\hat \sigma_r$ the standard deviation of the group's rewards. The objective keeps the clipped surrogate of [[Proximal policy optimization|PPO]] but replaces its learned value function with the group-relative baseline, and adds the KL divergence against the reference policy $\mathbb{P}_{\theta_{\text{ref}}}$ to the loss; PPO instead penalizes the KL in the reward, and the reference policy is usually the initial model that training starts from (Equations (2) and (3)).

> [!notation]
> - $q$ — a question: a prompt from the training set.
> - $c_i$ — the $i$-th output, or completion, sampled for a question, a sequence of tokens; $c_{i,t}$ is its $t$-th token and $c_{i,<t}$ the tokens before it.
> - $G$ — the number of outputs sampled for one question.
> - $\rho_{i,t}$ — the ratio of the probability that the policy gives token $c_{i,t}$ to the probability that the policy that sampled the group gives it.
> - $r_i$ — the reward of the $i$-th output, given by the reward model.
> - $\hat A_{i,t}$ — the group-relative advantage of token $t$ of output $i$.
> - $\varepsilon$ — the half-width of the interval in which the ratio is clipped.
> - $\beta$ — the coefficient of the KL divergence between the trained policy and the reference policy.
> - $\mathcal{J}$ — the objective of the algorithm: the expected clipped surrogate less the KL divergence, which training maximizes.
> - $\operatorname{clip}(\rho_{i,t}, 1-\varepsilon, 1+\varepsilon)$ — the ratio brought into the interval $[1-\varepsilon, 1+\varepsilon]$: the lower end if it is below it, the upper end if it is above it, and the ratio otherwise.

```quote
As the value function employed in PPO is typically another model of comparable size as the policy model, it brings a substantial memory and computational burden. Additionally, during RL training, the value function is treated as a baseline in the calculation of the advantage for variance reduction. While in the LLM context, usually only the last token is assigned a reward score by the reward model, which may complicate the training of a value function that is accurate at each token. To address this, as shown in Figure 4, we propose Group Relative Policy Optimization (GRPO), which obviates the need for additional value function approximation as in PPO, and instead uses the average reward of multiple sampled outputs, produced in response to the same question, as the baseline. More specifically, for each question $q$, GRPO samples a group of outputs $\{o_{1},o_{2},\cdots,o_{G}\}$ from the old policy $\pi_{\theta_{old}}$ and then optimizes the policy model by maximizing the following objective:
```

## Remarks

- The source writes the policy as `π_θ`, the policy that sampled the group as `π_{θ_old}`, the reference policy as `π_ref`, the outputs as `o_i`, their tokens as `o_{i,t}`, the group size as `G`, the rewards as `r_i`, the advantage as `\hat{A}_{i,t}` and the clipping parameter as `ε`; this note writes the probability of a token under the policy as $\mathbb{P}_\theta(c_{i,t} \mid q, c_{i,<t})$, because $\pi$ is the wiki's circle constant, and writes an output as $c_i$ because $o$ is the wiki's order of growth.
- The KL divergence is not computed exactly: the source estimates it per token by $\mathbb{P}_{\theta_{\text{ref}}} / \mathbb{P}_\theta - \log\left(\mathbb{P}_{\theta_{\text{ref}}} / \mathbb{P}_\theta\right) - 1$, which it says is guaranteed to be positive (Equation (4)).
- With process supervision, a [[Process reward model]] scores each step of an output; the rewards of all steps of the group are normalized by their mean and standard deviation, and the advantage of a token is the sum of the normalized rewards of the steps that end at it or after it (Section 4.1.3).
- In the experiments of the paper the policy is updated by a single step after each exploration stage, with 64 outputs sampled per question, a KL coefficient of 0.04, a learning rate of 1e-6, a maximum length of 1024 tokens and a batch size of 1024 (Section 4.2).
