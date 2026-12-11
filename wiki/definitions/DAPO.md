---
type: definition
kind: procedure
family: rl-algorithm
summary: "A policy-gradient algorithm for language models: clipped group-relative updates with separate clipping bounds, token-level loss, dynamic sampling of prompts, and a length-aware penalty near the maximum response length."
axis: algorithm
source: "[[yu2025dapo]]"
locator: "Section 3, Equation 8"
variant-of: "[[Group relative policy optimization]]"
approach: policy-gradient
on-policy: true
value-function: false
world-model: false
trust-region: clipping
baseline: group-mean
action-space: [discrete]
review: draft
---

**DAPO** (Decoupled Clip and Dynamic sAmpling Policy Optimization) is a policy-gradient algorithm that trains a language model against a verifiable outcome reward, with no value function and no KL penalty. It is built on [[Group relative policy optimization]] and changes four things in it. Each question $q$ has a group of $G$ responses $s_1, \dots, s_G$ sampled from the behaviour policy, and the policy is updated to maximise

$$J(\theta) = \mathbb{E}\Bigg[\frac{1}{\sum_{i=1}^{G} |s_i|} \sum_{i=1}^{G} \sum_{t=1}^{|s_i|} \min\Big(u_{i,t}(\theta)\, \hat A_{i,t},\ \operatorname{clip}_{\varepsilon_{\text{low}}, \varepsilon_{\text{high}}}\big(u_{i,t}(\theta)\big)\, \hat A_{i,t}\Big)\Bigg],$$

subject to keeping only prompts whose responses are neither all correct nor all wrong, where $u_{i,t}(\theta)$ is the ratio of the probability of token $t$ of response $s_i$ under the current and the behaviour policy, and $\hat A_{i,t}$ is the reward of the whole response $r_i$ centred by the mean of the group and divided by its standard deviation. The clipping bounds are decoupled, and the upper bound $\varepsilon_{\text{high}}$ is raised above the lower one $\varepsilon_{\text{low}}$, which the paper reports leaves more room for low-probability "exploration" tokens to gain probability and enhances the entropy of the policy in its experiments (Section 3.1, Figure 2); the values are those of its runs (Section 4.1), not part of the definition. The loss is divided by the total number of tokens of the group rather than averaged within each response, so that, as the paper says, longer sequences can have more influence on the overall gradient update than shorter ones. Prompts whose whole group is correct or wholly wrong give a zero advantage and no gradient; sampling continues until the batch holds only prompts of intermediate accuracy. Responses longer than the maximum length $L_{\max}$ minus a cache $L_{\text{cache}}$ receive, on top of the correctness reward, a penalty that falls from $0$ and reaches its full size $-1$ once the response exceeds the maximum length $L_{\max}$, and the loss of a response beyond the maximum is masked, instead of a punitive reward for every truncated response.

> [!notation]
> - $q$ — a question: the input the policy is given, paired with an answer that a rule checks.
> - $s_i$ — a response: a sequence of tokens generated for the question $q$; $|s_i|$ is its number of tokens and $s_{i,t}$ its token $t$.
> - $r_i$ — the outcome reward of the response $s_i$, from the rule that checks its answer.
> - $\hat A_{i,t}$ — the advantage of response $i$ at token $t$: its reward $r_i$ centred by the mean of the group's rewards and divided by their standard deviation.
> - $u_{i,t}(\theta)$ — the importance ratio of token $s_{i,t}$: its probability under the policy with parameters $\theta$, divided by its probability under the behaviour policy.
> - $\varepsilon_{\text{low}}$ — the lower clipping bound of the importance ratio.
> - $\varepsilon_{\text{high}}$ — the upper clipping bound of the importance ratio.
> - $\operatorname{clip}_{\varepsilon_{\text{low}}, \varepsilon_{\text{high}}}$ — the clipping of a value to the interval $[1 - \varepsilon_{\text{low}},\, 1 + \varepsilon_{\text{high}}]$.
> - $J(\theta)$ — the objective the policy maximises, an average over the questions and the responses of a batch.
> - $G$ — the number of responses sampled for one question.

```quote
We propose the Decouple Clip and Dynamic sAmpling Policy Optimization (DAPO) algorithm. DAPO samples a group of outputs $\{o_{i}\}_{i=1}^{G}$ for each question $q$ paired with the answer $a$, and optimizes the policy via the following objective: [...] We increase the value of $\varepsilon_{\text{high}}$ to leave more room for the increase of low-probability tokens.
```

## Remarks

- The source writes the policy as `π`, the parameters as `θ` and `θ_old`, the question-answer pair as `(q, a)`, the response as `o_i` and its reward as `R_i`; this note keeps `θ` and `q`, and writes them $s_i$, $r_i$ and $u_{i,t}(\theta)$, because $o$ is an order of growth and $R$ is the risk in the wiki's notation.
- The objective above is Equation 8 of the source, whose clipping interval is $[1-\varepsilon_{\text{low}}, 1+\varepsilon_{\text{high}}]$, and whose constraint keeps a prompt only while its group holds at least one correct and at least one incorrect response; the constraint is what the source calls Dynamic Sampling (Equation 11), and the token-level normalisation $\frac{1}{\sum_i |s_i|}$ is what it calls the Token-Level Policy Gradient Loss (Equation 12). Equations 10 and 12 repeat Equation 8 with the two changes highlighted.
- The source removes the KL term of [[Group relative policy optimization]]: the KL penalty regulates the divergence from the frozen reference policy, which suits the RLHF scenario, but during training of a long chain-of-thought reasoning model the model distribution can diverge significantly from the initial model; the paper therefore excludes the KL term (Section 2.3).
- In its experiments the clipping bounds are $\varepsilon_{\text{low}} = 0.2$ and $\varepsilon_{\text{high}} = 0.28$ (Section 4.1); these are the values of one run, not part of the definition.
- The length-aware penalty of Equation 13 is called Soft Overlong Punishment: it is added to the rule-based correctness reward, and reaches its full size $-1$ once the response exceeds the maximum length $L_{\max}$. The paper's prose before the equation says that "within this interval, the longer the response, the greater the punishment it receives", while the equation itself makes the penalty $\frac{(L_{\max}-L_{\text{cache}})-|y|}{L_{\text{cache}}}$ fall from $0$ to $-1$ as the length $|y|$ grows through the interval; the body of this note follows the equation. Overlong Filtering is the separate strategy that masks the loss of truncated samples.
- The reward is rule-based: a verifiable task's outcome reward is $+1$ when the predicted answer is equivalent to the ground truth and $-1$ otherwise (Equation 7), so no learned reward model is used.
- [[Group relative policy optimization]] is planned on the hub [[Reinforcement learning]] but not yet written.
