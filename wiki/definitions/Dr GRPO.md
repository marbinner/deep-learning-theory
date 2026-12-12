---
type: definition
kind: procedure
family: rl-algorithm
aliases: [Dr. GRPO]
summary: "GRPO with the per-response length normalization and the group standard-deviation normalization removed, so that the clipped surrogate carries each output's reward unweighted and every question enters the update with the same weight."
axis: algorithm
source: "[[liu2025understanding]]"
locator: "Section 3.2"
variant-of: "[[Group relative policy optimization]]"
approach: policy-gradient
on-policy: true
value-function: false
trust-region: clipping
baseline: group-mean
action-space: [discrete]
review: draft
---

**Dr GRPO** (GRPO Done Right) is a policy-gradient algorithm for training a language model on a reward that changes [[Group relative policy optimization]] in one way: it drops GRPO's two normalizations, the division of each output's token terms by the length $\lvert c_i \rvert$ of the output and the division of the centered reward by the standard deviation of the group's rewards, so that every token carries the same weight and every question the same weight in the update. For a question $q$ it samples a group of $G$ outputs $c_1, \dots, c_G$ from the old policy $\mathbb{P}_{\theta_{\text{old}}}$, the policy before the update, scores each output with a reward model to obtain the rewards $r_1, \dots, r_G$, and maximizes

$$\mathcal{J}(\theta) = \mathbb{E}\left[\frac{1}{G}\sum_{i=1}^{G}\sum_{t=1}^{\lvert c_i \rvert}\left(\min\left(\rho_{i,t}\hat A_{i,t},\ \operatorname{clip}\left(\rho_{i,t}, 1-\varepsilon, 1+\varepsilon\right)\hat A_{i,t}\right)\right)\right],$$

where the expectation is over the questions and over the group sampled from the old policy, the ratio of the token probabilities is

$$\rho_{i,t} = \frac{\mathbb{P}_\theta(c_{i,t} \mid q, c_{i,<t})}{\mathbb{P}_{\theta_{\text{old}}}(c_{i,t} \mid q, c_{i,<t})},$$

and, when the reward is given once at the end of each output, the advantage of every token of output $i$ is the reward of the output less the mean reward of the group,

$$\hat A_{i,t} = r_i - \bar r,$$

with $\bar r$ the mean of the group's rewards $r_1, \dots, r_G$. The source reads GRPO's two normalizations as two biases: the length normalization weights the tokens of a long incorrect output less than those of a short one, so that the policy is penalized less for length among incorrect outputs, and the standard-deviation normalization gives a question whose group rewards agree with one another, an easy or a hard one, a larger weight than a question whose group rewards vary, a difficulty bias. Without them, and with the KL penalty against the reference policy removed, which the source does throughout its experiments because its reward is a rule-based verifier, the objective is the clipped surrogate of [[Proximal policy optimization]] with the advantage estimated by the Monte Carlo return of the output less the group mean as an unbiased baseline; the source shows that this advantage is the [[REINFORCE leave-one-out]] advantage of the output up to a factor that the group size sets and that the learning rate absorbs.

> [!notation]
> - $q$ — a question: a prompt from the training set.
> - $c_i$ — the $i$-th output, or completion, sampled for a question, a sequence of tokens; $c_{i,t}$ is its $t$-th token and $c_{i,<t}$ the tokens before it.
> - $G$ — the number of outputs sampled for one question.
> - $\rho_{i,t}$ — the ratio of the probability that the policy gives token $c_{i,t}$ to the probability that the policy that sampled the group gives it.
> - $r_i$ — the reward of the $i$-th output, given by the reward model.
> - $\hat A_{i,t}$ — the group-relative advantage of token $t$ of output $i$, less the division by the standard deviation of the group's rewards of [[Group relative policy optimization]]: its reward less the mean reward of the group.
> - $\bar r$ — the mean of the rewards of the $G$ outputs sampled for the question.
> - $\varepsilon$ — the half-width of the interval in which the ratio is clipped.
> - $\operatorname{clip}(\rho_{i,t}, 1-\varepsilon, 1+\varepsilon)$ — the ratio brought into the interval $[1-\varepsilon, 1+\varepsilon]$: the lower end if it is below it, the upper end if it is above it, and the ratio otherwise.
> - $\mathcal{J}$ — the objective of the algorithm: the expected clipped surrogate less no KL penalty, which training maximizes.

```quote
To avoid the aforementioned optimization bias in GRPO, we propose to simply remove the ${\color[rgb]{1,0,0}\frac{1}{|{\mathbf{o}}_{i}|}}$ and ${\color[rgb]{1,0,0}\operatorname{std}({\{R({\mathbf{q}},{\mathbf{o}}_{1}),\dots,R({\mathbf{q}},{\mathbf{o}}_{G})\}})}$ normalization terms. [...] Notably, these simple modifications recover the PPO objective in Eq. 2, with the advantage estimated by Monte Carlo return with an unbiased baseline (Sutton & Barto, 2018). [...] We refer to our new optimization algorithm as Dr. GRPO.
```

## Remarks

- The source writes the policy as `π_θ`, the policy that sampled the group as `π_{θ_old}`, the outputs as `o_i`, their tokens as `o_{i,t}`, the group size as `G`, the returns as `R(q, o_i)`, its mean as `mean(R)` and the advantage as `\hat{A}_{i,t}` and its unbiased version as `\tilde{A}_{i,t}`; this note follows [[Group relative policy optimization]] and writes the probability of a token under the policy as $\mathbb{P}_\theta(c_{i,t} \mid q, c_{i,<t})$ because $\pi$ is the wiki's circle constant, an output as $c_i$ because $o$ is the wiki's order of growth, the return as the reward $r_i$ because $R$ is the wiki's risk, and the mean as $\bar r$.
- The objective above carries no KL penalty because the source assumes it away for its setting, a rule-based verifier for the reward and a coefficient of zero (Section 3); [[Group relative policy optimization]] keeps the KL term of GRPO, and the two objectives differ by it as well as by the two normalizations.
- In the implementation of the source, the loss is divided by a constant, the generation budget, in place of the per-response token count; the derivations are in its Appendix A.
- The source reports that Dr. GRPO keeps the response length of incorrect answers from growing the way GRPO's does on Qwen2.5-Math-1.5B with a verifier reward on MATH questions, which it reads as mitigating overthinking (Section 3.2, Figure 5), and that its advantage equals the [[REINFORCE leave-one-out]] advantage up to a factor that the group size sets and that the learning rate absorbs (Appendix A).
