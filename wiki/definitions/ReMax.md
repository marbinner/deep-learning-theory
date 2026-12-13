---
type: definition
kind: procedure
family: rl-algorithm
summary: "REINFORCE for aligning a language model, in which the baseline subtracted from a sampled response's reward is the reward of that prompt's greedily sampled response."
axis: algorithm
source: "[[li2024remax]]"
locator: "Section 4.2, Equations (8) and (9)"
variant-of: "[[REINFORCE]]"
approach: policy-gradient
on-policy: true
value-function: false
world-model: false
trust-region: none
action-space: discrete
review: draft
---

**ReMax** is a [[REINFORCE]] policy-gradient procedure for aligning a language model with a reward model, in which the baseline subtracted from the reward of a sampled response is the reward of the prompt's greedily sampled response, so that no value function is trained. The policy is the language model, $\mathbb{P}_\theta(a \mid q, c)$ the probability it assigns to the token $a$ after the prompt $q$ and the tokens $c$ generated so far; a reward model scores a whole response, $r(q, u)$ for the response $u = (a_1, \dots, a_T)$, with the reward zero at every token but the last (the source's Eq. 3), and the goal is to maximize the expected reward of the response under the policy (its Eq. 1). For each prompt $q$ of a batch, a response $u$ is sampled from the policy and a second response $u^\star$ is drawn greedily, every token of it being an $\arg\max$ of the policy's next-token distribution; the gradient estimate sums, over the prompts and over the tokens of the sampled response, the gradient of the log-probability of each token weighted by the reward difference,

$$\hat g = \frac{1}{N} \sum_{i=1}^{N} \sum_{t=1}^{\lvert u^i \rvert} \nabla_\theta \log \mathbb{P}_\theta\!\left(a^i_t \mid q^i, a^i_{1:t-1}\right) \left[ r(q^i, u^i) - r(q^i, u^{\star,i}) \right],$$

where $N$ is the number of prompts, $\lvert u^i \rvert$ the number of tokens of the sampled response $u^i$, the superscript $i$ labels the prompt and its two responses, and $u^{\star,i}$ is the greedy response of the prompt $q^i$; the parameters follow gradient ascent on it, and the loss it comes from is the negative log-likelihood of the sampled tokens weighted by the reward difference, which makes ReMax a reward-weighted likelihood maximization on samples of the policy itself. The baseline depends on the prompt and on the policy but not on the sampled response, so the estimator is unbiased, and it adapts to both the prompt and the training process: it normalizes the reward of a random response against the reward of the greedy one, which balances the reward magnitudes across prompts. The source states the KL penalty against a reference model as an addition to the reward (its Appendix B) and keeps the reference model for it, while removing from PPO everything trained with the value model.

> [!notation]
> - $q$ — a prompt: the input the response answers; $q^i$ is the prompt of the $i$-th element of the batch.
> - $u$ — a response: a sequence of tokens $(a_1, \dots, a_T)$; $u^i$ is the response sampled for the prompt $q^i$ and $u^{\star,i}$ its greedy counterpart.
> - $a$ — a token: the action drawn from the policy; $a_t$ is the $t$-th token of a response, $a_{1:t-1}$ the tokens before it.
> - $c$ — the tokens generated so far after a prompt: the context the policy conditions on before the token $a$.
> - $r(q, u)$ — the reward of the response $u$ to the prompt $q$, given by the reward model; the reward of every token but the last is zero.
> - $N$ — the number of prompts in the batch whose gradients are averaged.
> - $T$ — the length of a response: the number of tokens, padded after the end-of-sentence token when the response ends earlier.

```quote
where the action  $a_{t}^{i}\sim\pi_{\theta}(\cdot|x^{i},a_{1:t-1}^{i})$ , and  $b_{\theta}(x^{i})$  is a baseline value. Our choice for  $b_{\theta}(x^{i})$  is

 $\displaystyle b_{\theta}(x^{i})=r(x^{i},\macc@depth\char 1\relax\macc@set@skewchar\macc@nested@a 111{a}_{1:T}^{i}),\,\macc@depth\char 1\relax\macc@set@skewchar\macc@nested@a 111{a}_{t}^{i}\in\mathop{\rm argmax}\pi_{\theta}(\cdot|x^{i},{\macc@depth\char 1\relax\macc@set@skewchar\macc@nested@a 111{a}}^{i}_{1:t-1}).$ 

(9)

This baseline value can be obtained by greedily sampling a response and calculating the associated reward value. We name this algorithm “ReMax”, due to its foundation in REINFORCE and the use of the argmax operator.
```

## Remarks

- The source writes the policy as `π_θ`, the prompt as `x`, a response as `a_{1:T}`, its tokens as `a_t`, the reward as `r(x, a_{1:T})`, the baseline as `b_θ(x)` and the number of prompts as `N`; this note writes the probability of a token under the policy as $\mathbb{P}_\theta(a \mid q, c)$ because $\pi$ is the wiki's circle constant, the prompt as $q$ as [[Group relative policy optimization]] does because $x$ is the wiki's input, and a response as $u$ because $a$ is the wiki's action and a single token. The source's score function $s_\theta$ is written here as $\nabla_\theta \log \mathbb{P}_\theta$.
- The greedy response $u^\star$ is drawn with every token an $\arg\max$ of the next-token distribution (the source's Eq. 9), which in practice the implementation samples greedily; the baseline value is thus the reward of the mode of the reward distribution over responses of the prompt, and the source notes that unbiasedness needs only that the baseline be statistically independent of the sampled response (Section 4.3).
- The estimator is unbiased for the reward-maximization objective, and its variance is bounded by a constant times the squared largest reward, the squared response length and the squared upper bound of the norm of the score function, divided by the number of prompts (Proposition 1); with learning rates of order $1/\sqrt{k}$ it converges to a stationary point in expectation (Proposition 2). In a 2-armed bandit with a softmax policy, its variance is no larger than that of REINFORCE without a baseline when the optimal action's probability is at most one half plus one half of the reward gap ratio, and it may be larger in the worst case, which stays bounded (Proposition 3); the source reads the larger worst-case variance as acceptable, since over-optimizing the language model is to be avoided anyway (Section 4.3).
- The source positions ReMax between two neighbours: against [[Proximal policy optimization]], it removes the value model and four hyper-parameters (importance-sampling clipping, the GAE coefficient, the value model's learning rate and the off-policy epochs) and reports about 46% less GPU memory when training a 7B model, with training about 1.6 times faster on its hardware; against direct preference optimization, it is online — it samples responses from the current policy — and is not bound to the Bradley-Terry model or to a KL-regularized objective, so it can fine-tune on prompts without preference annotations (Sections 1.1 and 4.2).
- The `baseline` property of the catalogue is left out: its values name baselines that subtract a quantity estimated from other samples or a learned function — the mean of a group, the mean of the other samples, a critic — while ReMax's baseline is the reward of the prompt's greedy response, which none of them names. The source names no value for it that fits (Table 1 contrasts the adaptive baselines of PPO, REINFORCE and DPO without giving the property's values).