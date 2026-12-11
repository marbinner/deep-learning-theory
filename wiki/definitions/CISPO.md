---
type: definition
kind: procedure
family: rl-algorithm
aliases: [Clipped importance-sampling policy optimization]
summary: "A policy-gradient algorithm for language models that clips the importance-sampling weight of each token instead of its update, so that every token keeps contributing to the gradient."
axis: algorithm
source: "[[minimax2025scaling]]"
locator: "Section 3.1, Equations 4 and 5"
variant-of: "[[Group relative policy optimization]]"
built-from: ["[[REINFORCE]]", "[[DAPO]]"]
approach: policy-gradient
on-policy: true
value-function: false
world-model: false
trust-region: none
baseline: group-mean
action-space: [discrete]
review: draft
---

**CISPO** (Clipped IS-weight Policy Optimization) is a policy-gradient algorithm that trains a language model on a reward with the likelihood-ratio policy gradient, changed so that the importance-sampling weight of each token is clipped in place of the token's update. For a question $q$ it samples a group of $G$ responses $c_1, \dots, c_G$ from the old policy $\mathbb{P}_{\theta_{\text{old}}}$, takes the advantage $\hat A_{i,t}$ of every token of a response to be the reward of the response standardized within the group, as in [[Group relative policy optimization]], and maximizes

$$\mathcal{J}(\theta) = \mathbb{E}\left[\frac{1}{\sum_{i=1}^{G} \lvert c_i \rvert} \sum_{i=1}^{G} \sum_{t=1}^{\lvert c_i \rvert} \operatorname{sg}\left(\tilde\rho_{i,t}(\theta)\right) \hat A_{i,t} \log \mathbb{P}_\theta(c_{i,t} \mid q, c_{i,<t})\right],$$

where the expectation is over the questions and over the groups of responses sampled from the old policy, and

$$\tilde\rho_{i,t}(\theta) = \operatorname{clip}\left(\rho_{i,t}(\theta),\, 1 - \varepsilon_{\text{low}},\, 1 + \varepsilon_{\text{high}}\right)$$

is the clipped ratio of the probability that the policy gives token $c_{i,t}$ to the probability that the old policy gives it, which enters the objective through the stop-gradient $\operatorname{sg}$ and so as a constant. The loss is divided by the total number of tokens of the group rather than by the length of each response, and because the clipping holds the weight at the bound and does not remove the token's term, a token whose ratio has left the interval still contributes to the gradient, where the token clipping of PPO and GRPO drops it after the first update of the batch; the source reports that the gradient is slightly biased by the clipping. No lower bound on the weight is imposed in the source's experiments, where $\varepsilon_{\text{low}}$ is set large and only $\varepsilon_{\text{high}}$ is tuned, and there is no KL penalty.

> [!notation]
> - $\tilde\rho_{i,t}(\theta)$ — the clipped importance ratio of token $c_{i,t}$: the ratio $\rho_{i,t}(\theta)$ of its probability under the policy to its probability under the old policy, brought into the interval $[1-\varepsilon_{\text{low}}, 1+\varepsilon_{\text{high}}]$.
> - $\varepsilon_{\text{low}}$ — the largest amount by which the clipped importance ratio may fall below one.
> - $\varepsilon_{\text{high}}$ — the largest amount by which the clipped importance ratio may rise above one.
> - $\operatorname{sg}$ — the stop-gradient operation: the value passes forward through it and no gradient passes back.

```quote
Rather than clipping the token updates as in PPO/GRPO, we instead clip the importance sampling weight in Eq. 3 to stabilize training. We term our approach CISPO (Clipped IS-weight Policy Optimization). Adopting the group relative advantage from GRPO and the token-level loss (Yu et al., 2025; Liu et al., 2025b), CISPO optimizes the following objective: [...] where $\hat{r}_{i,t}(\theta)$ is the clipped IS weight: [...] We note that without weight clipping, $\mathcal{J}_{\text{CISPO{}}}$ reduces to the standard policy gradient objective. In our experiments, we did not impose a lower bound on the IS weight by setting $\epsilon^{IS}_{low}$ to a large value; instead, we only tuned $\epsilon^{IS}_{high}$.
```

## Remarks

- The source writes the policy as `π_θ`, the policy that sampled the group as `π_{θ_old}`, the responses as `o_i`, their tokens as `o_{i,t}`, the importance ratio as `r_{i,t}(θ)`, the clipped weight as `\hat{r}_{i,t}(θ)`, the advantage as `\hat{A}_{i,t}` and the clipping bounds as `\epsilon^{IS}_{low}` and `\epsilon^{IS}_{high}`; this note writes the responses $c_i$ because $o$ is the wiki's order of growth, the ratio $\rho_{i,t}$ as in [[Group relative policy optimization]], and the clipped weight $\tilde\rho_{i,t}$.
- The source writes the expectation over a question with its answer and over the group of responses; the answer does not appear in the objective, which is written here over the question alone. Equation 4 of the source is the objective and Equation 5 the clipped weight; Equations 6 and 7 give a unified form with a token-wise mask that can reproduce the mask of the PPO trust region, which the source presents as a general formulation and not as the algorithm it uses.
- The source says that CISPO "abandons the trust region constraint" and clips the importance-sampling weight instead (Section 1), and that there is no KL penalty term (Section 3.1); the entry therefore records no trust region.
- The source samples each group from the old policy and describes the repeated updates of a batch as off-policy updates, which the importance-sampling weight corrects (Section 3.1); the data are those of the policy of the current iteration, which the entry records as on-policy.
- The source takes the dynamic sampling and the length penalty from DAPO (Section 3.1), and when it extends the output length to 80K tokens it decreases $\varepsilon_{\text{high}}$ together with the gradient-clipping threshold to stabilize generation (Section 5).
- The controlled comparison is on Qwen2.5-32B-base on AIME 2024, where the source reports that CISPO matches DAPO with half of the training steps (Section 3.1, Figure 2).
