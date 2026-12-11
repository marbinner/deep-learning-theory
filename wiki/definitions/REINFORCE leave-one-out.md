---
type: definition
kind: procedure
family: rl-algorithm
aliases: [RLOO]
summary: "A multi-sample REINFORCE estimator that subtracts the mean return of the other samples as the baseline of each sample's gradient."
axis: algorithm
source: "[[ahmadian2024back]]"
locator: "Section 2.3"
variant-of: "[[REINFORCE]]"
approach: policy-gradient
on-policy: true
value-function: false
world-model: false
trust-region: none
baseline: leave-one-out
action-space: discrete
review: draft
---

**REINFORCE leave-one-out** (RLOO) is a policy-gradient procedure that learns from a return observed on whole samples: for a state it draws $k$ independent actions from the policy, and each action's return is measured against the mean return of the other $k-1$ actions as a baseline. With $s$ a state, $a$ an action, $u(s, a)$ the return of an action in a state, $\theta$ the parameters of the policy and $\eta$ the learning rate, the update is

$$\theta \leftarrow \theta + \eta \, \frac{1}{k} \sum_{i=1}^{k} \Bigl( u(s, a_i) - \frac{1}{k-1} \sum_{j \ne i} u(s, a_j) \Bigr) \nabla_\theta \log \mathbb{P}_\theta(a_i \mid s),$$

for $a_1, \dots, a_k$ drawn independently from $\mathbb{P}_\theta(\cdot \mid s)$. The source models the whole completion of a prompt as one action, so $s$ is the prompt and $a$ a completion, and $u$ is its KL-shaped reward: the score of a reward model less a KL penalty against the reference policy. Each leave-one-out mean is an unbiased estimate of the expected return of the state from the other samples, so the gradient estimate stays unbiased and its variance falls.

```quote
The baseline in Eq. 8 is simple to implement and computationally cheap. However, it can be improved upon if we have access to multiple online samples, that can be used for further unbiased variance reduction:
[...]
This is the intuition behind the REINFORCE Leave-One-Out (RLOO) estimator, proposed by (Kool et al., 2019):

$$\begin{split}\frac{1}{k}&\sum_{i=1}^{k}[R(y_{(i)},x)-\frac{1}{k-1}\sum_{j\neq{i}}R(y_{(j)},x)]\nabla\log\pi(y_{(i)}|x)\text{ for }y_{(1)},...,y_{(k)}\overset{i.i.d}{\sim}\pi_{\theta}(.|x)\\
\end{split}$$
```

> [!notation]
> - $s$ — a state of the decision problem: the prompt that a completion answers.
> - $a$ — an action: a whole completion, which the source models as one action rather than one token.
> - $u(s, a)$ — the return of a completion for a prompt: the reward model's score less the KL penalty.

## Remarks

- The source writes the prompt as `x`, the completion as `y`, the return as `R` and the number of samples as `k`; this note writes them as $s$, $a$, $u$ and $k$, because the wiki's $x$ and $y$ are an input and a label and its $R$ is a risk.
- The source's return is the KL-shaped reward, the reward model's score less a penalty with weight `β` on the logarithm of the ratio of the policy's probability of the completion to that of the reference policy (its Eq. 3). The leave-one-out estimator is applied to this return.
- The source reports experiments with $k = 2$ and $k = 4$ online samples per prompt, in which, with the same number of samples, RLOO reaches higher win-rates than RAFT and higher win-rates than PPO, DPO and REINFORCE with a moving-average baseline (its Table 1).
- The source calls RLOO a multi-sample extension of REINFORCE and says that the rewards of each sample serve all the other samples as a baseline, and that the updates of the samples are averaged into a variance-reduced multi-sample Monte-Carlo estimate.