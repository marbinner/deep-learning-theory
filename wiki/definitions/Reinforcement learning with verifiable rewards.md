---
type: definition
kind: procedure
family: rl-algorithm
summary: "Reinforcement learning of a language model against a reward that a verification function computes by checking the completion, such as an answer that matches the ground truth."
axis: algorithm
source: "[[lambert2024tulu]]"
locator: "Section 6, Equations 7 and 8"
variant-of: "[[Reinforcement learning from human feedback]]"
built-from: "[[Proximal policy optimization]]"
approach: actor-critic
on-policy: true
value-function: true
world-model: false
trust-region: kl-penalty
baseline: critic
action-space: discrete
review: draft
---

**Reinforcement learning with verifiable rewards** (RLVR) is a method of training a language model by reinforcement learning that keeps the objective of [[Reinforcement learning from human feedback]] but replaces its learned reward model with a verification function $v$ that checks the completion. With $x$ a prompt, $y$ a completion, $\mathbb{P}_\theta$ the distribution over completions of the policy with parameters $\theta$, $\mathbb{P}_{\mathrm{ref}}$ a fixed reference model, $\beta$ the coefficient of the penalty and $\alpha$ the reward of a completion that the verifier accepts, the policy maximizes

$$\max_{\theta}\ \mathbb{E}_{x}\ \mathbb{E}_{y \sim \mathbb{P}_\theta(\cdot \mid x)} \left[ v(x,y) - \beta \operatorname{KL}\bigl( \mathbb{P}_\theta(\cdot \mid x) \,\Vert\, \mathbb{P}_{\mathrm{ref}}(\cdot \mid x) \bigr) \right], \qquad v(x,y) = \begin{cases} \alpha & \text{if the completion is correct,} \\ 0 & \text{otherwise,} \end{cases}$$

where the correctness of a completion is decided by a deterministic verification function and not by a learned model. The source optimizes the objective with [[Proximal policy optimization]] (PPO), whose value model it initializes from a reward model, and it sets $\alpha = 10$. It applies the method to mathematics, where the final answer is extracted from the completion and compared with the ground truth, and to instruction following, where a verifier for each constraint of a prompt checks the completion ([[lambert2024tulu]], Section 6).

```quote
In Tülu 3, we introduce Reinforcement Learning with Verifiable Rewards (RLVR), a novel method for training language models on tasks with verifiable outcomes such as mathematical problem-solving and instruction following. RLVR leverages the existing RLHF objective but replaces the reward model with a verification function, as shown conceptually in Figure 18. [...] RLVR is based on a simple principle, common in RL literature, applied to language models: the policy only receives a reward when its generated responses are verifiably correct. More specifically, RLVR optimizes the following objective: [...] where $v$ is the verifiable reward function. $v$ takes in a prompt and completion pair $(x,y)$, and checks if the answer is correct within the generated text: [...] We train models with RLVR following preference finetuning, and we use the PPO (Schulman et al., 2017) algorithm to optimize for the RLVR objective.
```

> [!notation]
> - $v$ — the verifiable reward function: the reward that the verification function gives to a completion of a prompt.
> - $\alpha$ — the reward that the verifier gives to a completion it accepts.
> - $\beta$ — the coefficient of the Kullback–Leibler penalty: the weight with which the divergence of the policy from the reference model enters the objective.

## Remarks

- The source writes the policy as `π_θ`, the reference model as `π_ref`, the coefficient of the penalty as `β` and the reward of a correct completion as `α`; this note writes the policy as $\mathbb{P}_\theta$, because $\pi$ is the wiki's circle constant, and keeps $\beta$ and $\alpha$.
- The objective of Equation 7 is optimized with PPO, whose surrogate objective also clips the ratio of the new probability of a completion to the old one, with the clipping coefficient `ε` set to $0.2$ (Table 21). The `trust-region` property records the KL penalty that stands in the objective itself; the clipping is what PPO adds on top of it.
- The reward is binary and its size is fixed: the source sets $\alpha = 10$ from pilot experiments and does not tune it further (Section 6).
- The source builds its verifiable prompt set from the GSM8K and MATH training sets, with the final answer extracted and compared with the ground truth — exactly for GSM8K, and by the "flex" MATH evaluation logic for MATH — and from instruction-following prompts with a verifier for each constraint template: 29,946 prompts in all, of which 7,473 are GSM8K, 7,500 MATH and 14,973 instruction following (Section 6.1, Table 22).
- The source reports that lowering $\beta$, so that the policy diverges further from the initial model, tends to lower the average score over its evaluations as the KL divergence grows, and calls this overoptimization (Section 6.2.1, Figures 21 and 22). This is an observation about its own runs and not a property of the definition.
- The source trains with RLVR after supervised fine-tuning and preference tuning, and reports that the gains are on the evaluations that the verifiers target (Section 6.2.1, Figure 19).
